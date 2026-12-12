//! Disposable, local-only replay. Never opens a wallet or a remote RPC endpoint.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{packed, prelude::*};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

mod chain;

mod authorization;
#[cfg(test)]
mod receipts;
mod transcript;
use authorization::*;
use chain::*;
use transcript::*;

const UNIT: u64 = 1000 * SHANNONS;
type SignerFn = Box<dyn Fn(&[u8]) -> Result<Vec<u8>>>;
struct Key {
    public: Vec<u8>,
    sign: SignerFn,
}

fn lock(group: usize, codes: &[String], public: &[Vec<u8>], translated: bool) -> Value {
    json!({"code_hash":codes[code_index(group,translated)], "hash_type":"data2", "args":hex0x(&arguments(group,public))})
}

fn load_files(root: &Path) -> Result<Vec<Vec<u8>>> {
    Ok(FILES.iter().map(|file| fs::read(root.join(file))).collect::<std::io::Result<Vec<_>>>()?)
}

fn deploy(net: &mut CkbDevnet, base: &str, files: &[Vec<u8>], codes: &[String], public: &[Vec<u8>]) -> Result<Value> {
    let mut outputs = vec![];
    let mut data = vec![];
    let mut capacity = 0;
    let miner = always_success_lock("0x");
    for code in files {
        let cap = (code.len() as u64 + 100) * SHANNONS;
        outputs.push(output(cap, &miner));
        data.push(hex0x(code));
        capacity += cap;
    }

    for translated in [false, true] {
        for (i, group) in [0, 1, 0].into_iter().enumerate() {
            outputs.push(output(UNIT, &lock(group, codes, public, translated)));
            capacity += UNIT;
            data.push(hex0x(&vec![0x61 + i as u8; 3 + i]));
        }
    }
    let funding = net.collect_spendable(capacity + UNIT)?;
    let inputs = funding_cells(&funding);
    outputs.push(output(funding["total_capacity"].as_u64().context("total")? - capacity, &miner));
    data.push("0x".into());
    let setup = transaction(inputs, outputs, data, vec![always_success_dep(base)], vec!["0x".into(); inputs.len()], vec![])?;
    commit(net, &setup, "deploy and fund both legs")
}

fn heads(second: bool) -> &'static [(usize, usize)] {
    if second { &[(0, 2)] } else { &[(0, 0), (1, 1)] }
}

fn unsigned(
    deployment: &Value,
    parent: &Value,
    codes: &[String],
    public: &[Vec<u8>],
    translated: bool,
    second: bool,
) -> Result<Value> {
    let deployed = committed_transaction_hash(deployment)?;
    let mut dependencies = vec![];
    for &(_, group) in heads(second) {
        for arm in [translated, false] {
            let index = code_index(group, arm);
            if !dependencies.contains(&index) {
                dependencies.push(index);
            }
        }
    }
    let deps = dependencies.into_iter().map(|i| json!({"out_point":out_point(deployed,i as u64),"dep_type":"code"})).collect();
    let (inputs, group, amount, data, witnesses) = if second {
        (vec![input(parent, 0)], 0, 3 * UNIT - 2 * SHANNONS, b"return".to_vec(), vec![witness(None), hex0x(b"second extension")])
    } else {
        let start = FILES.len() as u64 + if translated { 3 } else { 0 };
        (
            (start..start + 3).map(|i| input(parent, i)).collect(),
            2,
            3 * UNIT - SHANNONS,
            b"rotated".to_vec(),
            vec![witness(None), witness(None), hex0x(b"same group continuation"), hex0x(b"first extension")],
        )
    };
    transaction(
        &inputs,
        vec![output(amount, &lock(group, codes, public, translated))],
        vec![hex0x(&data)],
        deps,
        witnesses,
        vec![],
    )
}

struct Control {
    name: &'static str,
    head: usize,
    exit: i64,
    tx: Value,
}

fn controls(tx: &Value, translated: bool, second: bool) -> Result<Vec<Control>> {
    let alter = |index: usize| -> Result<Value> {
        let mut changed = tx.clone();
        let mut data = decode_hex(tx["witnesses"][index].as_str().context("witness")?)?;
        *data.last_mut().context("empty witness")? ^= 1;
        changed["witnesses"][index] = json!(hex0x(&data));
        Ok(changed)
    };
    let mut rows = vec![];
    for &(head, _) in heads(second) {
        let mut sig = first(tx, head)?.lock().to_opt().context("signature")?.raw_data().to_vec();
        let end = sig.len();
        sig[end - 64] ^= 1;
        let mut changed = tx.clone();
        changed["witnesses"][head] = json!(witness(Some(sig)));
        rows.push(Control {
            name: if head == 1 { "second group signature" } else { "first group signature" },
            head,
            exit: BAD_SIGNATURE,
            tx: changed,
        });
    }
    if second {
        rows.push(Control { name: "extra witness", head: 0, exit: BAD_SIGNATURE, tx: alter(1)? });
        let mut changed = tx.clone();
        changed["witnesses"][0] = json!(witness(None));
        rows.push(Control { name: "absent lock field", head: 0, exit: if translated { 67 } else { BAD_FORMAT }, tx: changed });
        let mut changed = tx.clone();
        changed["outputs_data"][0] = json!(hex0x(b"Return"));
        rows.push(Control { name: "different output data", head: 0, exit: BAD_SIGNATURE, tx: changed });
    } else {
        rows.push(Control { name: "later group witness", head: 0, exit: BAD_SIGNATURE, tx: alter(2)? });
    }
    Ok(rows)
}

fn run(
    net: &CkbDevnet,
    deployment: &Value,
    codes: &[String],
    public: &[Vec<u8>],
    keys: &[Key],
    translated: bool,
) -> Result<Value> {
    let mut steps = vec![];
    for second in [false, true] {
        let parent = if second { &steps[0] } else { deployment };
        let mut tx = unsigned(deployment, parent, codes, public, translated, second)?;
        let mut messages = vec![];
        for &(head, group) in heads(second) {
            let msg = message(parent, &tx, head)?;
            tx["witnesses"][head] = json!(witness(Some(sign(group, keys, &msg)?)));
            messages.push(hex0x(&msg));
        }
        let mut rejected = vec![];
        for c in controls(&tx, translated, second)? {
            let group = heads(second)[c.head].1;
            let code = &codes[code_index(group, translated)];
            let source = format!("Inputs[{}].Lock", c.head);
            let result = net.dry_run_rejects(&c.tx, c.name, Some(&source), Some(code), Some(c.exit))?;
            rejected.push(result);
        }
        let mut receipt = commit(net, &tx, if second { "return" } else { "rotate" })?;
        receipt["rejected"] = json!(rejected);
        receipt["messages"] = json!(messages);
        steps.push(receipt);
    }
    Ok(json!(steps))
}

fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = String::from_utf8(Command::new(&binary).arg("--version").output()?.stdout)?;
    let revision = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &revision[..7])), "unexpected CKB version {version}");
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let files = load_files(Path::new("."))?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;
    let cellbase = &genesis["transactions"][0];
    let base = cellbase["hash"].as_str().context("genesis cellbase hash")?;

    let keys = keys()?;
    let public: Vec<_> = keys.iter().map(|k| k.public.clone()).collect();
    let codes: Vec<_> = files.iter().map(|f| ckb_hash_hex(f)).collect();
    let mut deployment = deploy(&mut net, base, &files, &codes, &public)?;
    let original = run(&net, &deployment, &codes, &public, &keys, false)?;
    let translated = run(&net, &deployment, &codes, &public, &keys, true)?;
    for i in 0..FILES.len() {
        deployment["tx"]["outputs_data"][i] = Value::Null;
    }
    let report = json!({"revision":revision,"ckb":version.trim(),"binary_sha256":sha256_hex(&fs::read(binary)?),
        "genesis":genesis["header"]["hash"],"cellbase":base,"public_keys":public.iter().map(|p|hex0x(p)).collect::<Vec<_>>(),
        "files":FILES,"code_hashes":codes,"sha256":files.iter().map(|f|sha256_hex(f)).collect::<Vec<_>>(),
        "deployment":deployment,"original":original,"cellscript":translated});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}
