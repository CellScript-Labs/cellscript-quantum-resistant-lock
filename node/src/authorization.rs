//! Required SHA2 plus optional SHAKE for the mixed group. Single-key groups
//! exercise the middle SHA2 key and the last SHAKE key separately.
use super::*;
use fips205::{
    slh_dsa_sha2_128s as sha2, slh_dsa_shake_128s as shake,
    traits::{KeyGen, SerDes, Signer},
};

pub const FILES: [&str; 2] = ["target/upstream.elf", "target/artifacts/policy.elf"];
pub const MESSAGE_DOMAIN: &[u8] = b"ckb-sphincs+-msg";
const FLAGS: [u8; 3] = [98, 98, 110];
pub const BAD_SIGNATURE: i64 = -1;
pub const BAD_FORMAT: i64 = 73;

pub fn code_index(_: usize, translated: bool) -> usize {
    usize::from(translated)
}

fn policy(group: usize) -> ([u8; 4], &'static [(usize, bool)]) {
    match group {
        0 => ([128, 1, 2, 3], &[(0, true), (1, false), (2, true)]),
        1 => ([128, 1, 1, 1], &[(1, true)]),
        2 => ([128, 1, 1, 1], &[(2, true)]),
        _ => unreachable!(),
    }
}

pub fn arguments(group: usize, public: &[Vec<u8>]) -> Vec<u8> {
    let (header, records) = policy(group);
    let mut data = header.to_vec();
    for &(i, _) in records {
        data.push(FLAGS[i]);
        data.extend(&public[i]);
    }
    digest(b"ckb-sphincs+-sct", &data).to_vec()
}

pub fn keys() -> Result<Vec<Key>> {
    macro_rules! key {
        ($p:ident) => {{
            let mut seeds = [[0; 16]; 3];
            for seed in &mut seeds {
                getrandom::fill(seed)?;
            }
            let (pk, sk) = $p::KG::keygen_with_seeds(&seeds[0], &seeds[1], &seeds[2]);
            Key {
                public: pk.into_bytes().to_vec(),
                sign: Box::new(move |msg| Ok(sk.try_sign(msg, &[], false).map_err(anyhow::Error::msg)?.to_vec())),
            }
        }};
    }
    Ok(vec![key!(sha2), key!(sha2), key!(shake)])
}

pub fn sign(group: usize, keys: &[Key], msg: &[u8]) -> Result<Vec<u8>> {
    let (header, records) = policy(group);
    let mut data = header.to_vec();
    for &(i, has_sig) in records {
        data.push(FLAGS[i] + u8::from(has_sig));
        data.extend(&keys[i].public);
        if has_sig {
            data.extend((keys[i].sign)(msg)?);
        }
    }
    Ok(data)
}

#[cfg(test)]
pub fn verify(group: usize, public: &[Vec<u8>], msg: &[u8], lock: &[u8]) -> Result<()> {
    use fips205::traits::Verifier;
    let (header, records) = policy(group);
    ensure!(lock.starts_with(&header));
    let mut bytes = &lock[4..];
    for &(i, has_sig) in records {
        ensure!(bytes.first() == Some(&(FLAGS[i] + u8::from(has_sig))));
        let pk: &[u8; 32] = bytes.get(1..33).context("key")?.try_into()?;
        ensure!(pk.as_slice() == public[i]);
        bytes = &bytes[33..];
        if has_sig {
            let sig: &[u8; 7856] = bytes.get(..7856).context("signature")?.try_into()?;
            if FLAGS[i] == 98 {
                ensure!(sha2::PublicKey::try_from_bytes(pk).map_err(anyhow::Error::msg)?.verify(msg, sig, &[]));
            } else {
                ensure!(shake::PublicKey::try_from_bytes(pk).map_err(anyhow::Error::msg)?.verify(msg, sig, &[]));
            }
            bytes = &bytes[7856..];
        }
    }
    ensure!(bytes.is_empty());
    Ok(())
}
