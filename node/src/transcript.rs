//! MessageAll for the input groups constructed by this test.
use super::*;
use ckb_types::bytes::Bytes;

pub fn packed_tx(tx: &Value) -> Result<packed::Transaction> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone())?.into())
}

pub fn digest(personal: &[u8], data: &[u8]) -> [u8; 32] {
    blake2b_simd::Params::new().hash_length(32).personal(personal).hash(data).as_bytes().try_into().unwrap()
}

fn append(data: &mut Vec<u8>, field: &[u8]) -> Result<()> {
    data.extend(u32::try_from(field.len())?.to_le_bytes());
    data.extend(field);
    Ok(())
}

pub fn first(tx: &Value, index: usize) -> Result<packed::WitnessArgs> {
    let bytes = decode_hex(tx["witnesses"][index].as_str().context("witness")?)?;
    Ok(packed::WitnessArgs::from_slice(&bytes)?)
}

pub fn witness(lock: Option<Vec<u8>>) -> String {
    let args = packed::WitnessArgs::new_builder()
        .lock(lock.map(Bytes::from).pack())
        .input_type(Some(Bytes::from_static(b"batch")).pack())
        .output_type(Some(Bytes::new()).pack())
        .build();
    hex0x(args.as_slice())
}

// Resolve each outpoint against its actual parent and group by the full Lock.
pub fn message(parent: &Value, tx: &Value, head: usize) -> Result<[u8; 32]> {
    let raw = packed_tx(tx)?;
    let prev = packed_tx(&parent["tx"])?;
    let inputs = raw.raw().inputs();
    let mut transcript = raw.calc_tx_hash().as_slice().to_vec();
    let mut locks = vec![];
    for inp in inputs.clone() {
        let out = inp.previous_output();
        ensure!(out.tx_hash() == prev.calc_tx_hash());
        let index = u32::from(out.index()) as usize;
        let cell = prev.raw().outputs().get(index).context("input outpoint")?;
        transcript.extend(cell.as_slice());
        append(&mut transcript, &prev.raw().outputs_data().get(index).context("input data")?.raw_data())?;
        locks.push(cell.lock());
    }
    ensure!(head < inputs.len() && !locks[..head].contains(&locks[head]));
    let args = first(tx, head)?;
    append(&mut transcript, args.input_type().as_slice())?;
    append(&mut transcript, args.output_type().as_slice())?;
    for (i, w) in raw.witnesses().into_iter().enumerate().skip(head + 1) {
        if i >= inputs.len() || locks[i] == locks[head] {
            append(&mut transcript, &w.raw_data())?;
        }
    }
    Ok(digest(MESSAGE_DOMAIN, &transcript))
}
