//! Independent coverage reconstruction from the resolved VM inputs.
use super::*;
use cellscript_artifact_checker::{
    code_origin::SuppliedInputCell,
    transcript::resolved::{Profile, Source, review},
};
use ckb_types::bytes::Bytes;
use std::io::Write;

pub(super) fn check(ctx: &Vm, tx: &Value, head: usize, translated: bool, domain: &[u8], expected: [u8; 32]) -> Result<()> {
    let packed = packed_tx(tx)?;
    let cells = packed
        .raw()
        .inputs()
        .into_iter()
        .map(|input| {
            let point = input.previous_output();
            let (cell, data) = ctx.get_cell(&point).context("unknown input")?;
            Ok((point, cell, data))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut observed = cells
        .iter()
        .map(|(point, cell, data)| {
            Ok(SuppliedInputCell { out_point: point.as_slice().try_into()?, output: cell.as_slice(), data })
        })
        .collect::<Result<Vec<_>>>()?;
    let owner: [u8; 32] = cells[head].1.lock().calc_script_hash().as_slice().try_into()?;
    ensure!(domain.len() <= 16);
    let mut personalization = [0; 16];
    personalization[..domain.len()].copy_from_slice(domain);
    let profile = Profile::ResolvedGroup { personalization };
    let current = review(packed.as_slice(), &observed, owner, profile)?;
    ensure!(current.digest == expected && current.coverage.group_inputs[0] == head);
    let rotate = cells.len() == 3;
    let group = if rotate && head == 0 { vec![0, 2] } else { vec![head] };
    ensure!(current.coverage.group_inputs == group);
    ensure!(current.coverage.absent_group_slots.is_empty());
    let updates = &current.coverage.updates;
    let start = 1 + cells.len() * 2;
    ensure!(updates[start].source == (Source::InputType { slot: head }) && updates[start].bytes == 9);
    ensure!(updates[start + 1].source == (Source::OutputType { slot: head }) && updates[start + 1].bytes == 4);
    ensure!(updates.last().context("extra")?.source == (Source::Extra { slot: cells.len() }));

    let args = first(tx, head)?;
    let seal = args.lock().to_opt().context("missing lock")?.raw_data();
    let replace = |slot: usize, bytes: &[u8]| -> Result<_> {
        let mut changed = tx.clone();
        changed["witnesses"][slot] = json!(hex0x(bytes));
        let p = packed_tx(&changed)?;
        Ok(review(p.as_slice(), &observed, owner, profile)?)
    };
    // The signer may exclude the entire lock even when its size changes.
    // The deployed verifier separately rejects a damaged proof.
    let unsigned = args.clone().as_builder().lock(None::<Bytes>.pack()).build();
    let pending = replace(head, unsigned.as_slice())?;
    ensure!(pending.digest == current.digest && pending.descriptor == current.descriptor);
    ensure!(pending.packed_hash != current.packed_hash);
    let absent = args.as_builder().output_type(None::<Bytes>.pack()).build();
    ensure!(replace(head, absent.as_slice())?.digest != expected);
    ensure!(replace(cells.len(), b"new extra")?.digest != expected);
    if rotate {
        ensure!((replace(2, b"new continuation")?.digest == expected) == (head == 1));
        ensure!(replace(1 - head, b"other signer")?.digest == expected);
    }
    let mut other = personalization;
    other[0] ^= 1;
    ensure!(
        review(packed.as_slice(), &observed, owner, Profile::ResolvedGroup { personalization: other })?.digest != expected
    );
    observed[cells.len() - 1].data = b"changed observation";
    ensure!(review(packed.as_slice(), &observed, owner, profile)?.digest != expected);
    observed[0].out_point[0] ^= 1;
    ensure!(review(packed.as_slice(), &observed, owner, profile).is_err());

    let path = Path::new(&std::env::var("RUN_DIR")?).join("coverage.jsonl");
    let line = json!({
        "transaction":hex0x(packed.calc_tx_hash().as_slice()), "translated":translated,
        "domain":std::str::from_utf8(domain)?, "lock":hex0x(&owner), "head_lock_bytes":seal.len(),
        "group":group, "digest":hex0x(&current.digest), "descriptor":current.descriptor,
        "packed":current.packed_hash,"omitted":current.coverage.omitted_slots,"updates":updates.len()
    });
    writeln!(fs::OpenOptions::new().append(true).create(true).open(path)?, "{line}")?;
    Ok(())
}
