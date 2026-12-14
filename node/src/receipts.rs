//! Recompute the complete spend graph from the recorded public keys.
use super::*;
use ckb_testtool::context::Context as Vm;
const CEILING: u64 = 3_500_000_000;
const BASE: &str = "0xf45444cf5da12e571a468cb521b52ba1e0b79adfb1ca7b42ab925b0c5dc6fc7e";
const GENESIS: &str = "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5";

fn insert(ctx: &mut Vm, receipt: &Value) -> Result<()> {
    let tx = packed_tx(&receipt["tx"])?;
    ensure!(receipt["status"]["status"] == "committed");
    let hash = tx.calc_tx_hash();
    ensure!(receipt["tx_hash"] == hex0x(hash.as_slice()));
    let raw = tx.raw();
    for (i, output) in raw.outputs().into_iter().enumerate() {
        let out = packed::OutPoint::new(hash.clone(), i as u32);
        ensure!(ctx.get_cell(&out).is_none());
        ctx.create_cell_with_out_point(out, output, raw.outputs_data().get(i).context("cell data")?.raw_data());
    }
    Ok(())
}

fn accept(ctx: &Vm, tx: &packed::Transaction, cycles: &Value) -> Result<()> {
    let expected = u64::from_str_radix(cycles.as_str().context("missing cycles")?.trim_start_matches("0x"), 16)?;
    let measured = ctx.verify_tx(&tx.clone().into_view(), CEILING)?;
    ensure!(measured == expected, "observed {measured}, recorded {expected}");
    Ok(())
}

struct Deployment<'a> {
    receipt: &'a Value,
    codes: &'a [String],
    public: &'a [Vec<u8>],
}

fn replay_step(ctx: &mut Vm, setup: &Deployment<'_>, parent: &Value, receipt: &Value, translated: bool, second: bool) -> Result<()> {
    let Deployment { receipt: deployment, codes, public } = *setup;
    let tx = &receipt["tx"];
    let mut reconstructed = unsigned(deployment, parent, codes, public, translated, second)?;
    let mut messages = vec![];
    for &(head, group) in heads(second) {
        let bytes = first(tx, head)?.lock().to_opt().context("absent signature")?.raw_data();
        let msg = message(parent, tx, head)?;
        verify(group, public, &msg, &bytes)?;
        reconstructed["witnesses"][head] = json!(witness(Some(bytes.to_vec())));
        messages.push(hex0x(&msg));
    }
    ensure!(receipt["messages"] == json!(messages));
    ensure!(tx == &reconstructed);
    let cases = controls(tx, second)?;
    let rejected = receipt["rejected"].as_array().context("rejections")?;
    ensure!(rejected.len() == cases.len());
    for (result, c) in rejected.iter().zip(cases) {
        let group = heads(second)[c.head].1;
        let code = &codes[code_index(group, translated)];
        let source = format!("Inputs[{}].Lock", c.head);
        ensure!(result["matched_expected"] == true && result["status"] == "rejected" && result["label"] == c.name);
        ensure!(result["expected"] == json!({"source":source,"data_hash":code,"error_code":c.exit}));
        let err = ctx.verify_tx(&packed_tx(&c.tx)?.into_view(), CEILING).expect_err("control accepted").to_string();
        for reason in [err.as_str(), result["reason"].as_str().context("reason")?] {
            ensure!(
                reason.contains(&source) && reason.contains(&code[2..]) && reason.contains(&format!("error code {} ", c.exit)),
                "{reason}"
            );
        }
    }
    accept(ctx, &packed_tx(tx)?, &receipt["cycles"])?;
    insert(ctx, receipt)
}

fn replay(mut saved: Value) -> Result<()> {
    ensure!(saved["revision"] == include_str!("../ckb.rev").trim() && saved["cellbase"] == BASE && saved["genesis"] == GENESIS);
    ensure!(saved["ckb"].as_str().is_some_and(|v| v.starts_with("ckb 0.207.0 (f7fa443 ")));
    ensure!(decode_hex(saved["binary_sha256"].as_str().context("binary hash")?)?.len() == 32);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let files = load_files(root)?;
    let codes: Vec<_> = files.iter().map(|f| ckb_hash_hex(f)).collect();
    ensure!(saved["files"] == json!(FILES) && saved["code_hashes"] == json!(codes));
    for (i, file) in files.iter().enumerate() {
        ensure!(saved["sha256"][i] == sha256_hex(file));
        let setup = &mut saved["deployment"]["tx"];
        ensure!(setup["outputs"][i] == output((file.len() as u64 + 100) * SHANNONS, &always_success_lock("0x")));
        ensure!(setup["outputs_data"][i].is_null());
        setup["outputs_data"][i] = json!(hex0x(file));
    }

    let mut ctx = Vm::new_with_deterministic_rng();

    let public = saved["public_keys"]
        .as_array()
        .context("public keys")?
        .iter()
        .map(|s| decode_hex(s.as_str().context("key")?))
        .collect::<Result<Vec<_>>>()?;
    ensure!(public.len() == 3 && public[0] != public[1] && public[1] != public[2] && public[0] != public[2]);
    let deployment = &saved["deployment"];
    let setup = &deployment["tx"];
    ensure!(setup["outputs"].as_array().context("deployment outputs")?.len() == FILES.len() + 7);
    insert(&mut ctx, deployment)?;
    let deployed = Deployment { receipt: deployment, codes: &codes, public: &public };
    for translated in [false, true] {
        for (i, group) in [0, 1, 0].into_iter().enumerate() {
            let j = FILES.len() + if translated { 3 } else { 0 } + i;
            ensure!(setup["outputs"][j] == output(UNIT, &lock(group, &codes, &public, translated)));
            ensure!(setup["outputs_data"][j] == hex0x(&vec![0x61 + i as u8; 3 + i]));
        }
        let steps = saved[if translated { "cellscript" } else { "original" }].as_array().context("steps")?;
        ensure!(steps.len() == 2);
        replay_step(&mut ctx, &deployed, deployment, &steps[0], translated, false)?;
        replay_step(&mut ctx, &deployed, &steps[0], &steps[1], translated, true)?;
    }
    Ok(())
}

fn recorded() -> Result<Value> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/signed.json");
    Ok(serde_json::from_slice(&fs::read(file)?)?)
}

#[test]
fn replay_signed_steps_and_controls() -> Result<()> {
    replay(recorded()?)
}

#[test]
fn mismatched_receipts_fail() -> Result<()> {
    let saved = recorded()?;
    let mut hash = saved.clone();
    hash["sha256"][0] = json!("wrong binary");
    ensure!(replay(hash).is_err());
    let mut signature = saved.clone();
    signature["original"][0]["tx"]["witnesses"][0] = saved["cellscript"][0]["tx"]["witnesses"][0].clone();
    ensure!(replay(signature).is_err());
    let mut coverage = saved;
    coverage["original"][0]["rejected"].as_array_mut().context("controls")?.pop();
    ensure!(replay(coverage).is_err());
    Ok(())
}

#[test]
#[ignore = "requires receipts from scripts/node.sh"]
fn replay_fresh_chain() -> Result<()> {
    let file = Path::new(&std::env::var("RUN_DIR")?).join("signed.json");
    replay(serde_json::from_slice(&fs::read(file)?)?)
}
