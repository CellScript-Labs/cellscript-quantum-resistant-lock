// SPDX-License-Identifier: MIT
//! Fixed-width, resolved Lock sessions for the translated arm of this study.
use super::*;
use cellscript_ckb_adapter::{
    ProtocolBundleCellDepObservation as Dep, ProtocolBundleLiveCellObservation as Cell,
    ProtocolBundleReadyToSignEvidence as Prep, protocol_bundle_dependency_resolution_evidence,
    protocol_bundle_live_resolution_evidence, protocol_bundle_ready_to_sign_evidence,
    signing::{Authority, RequestTranscript, Response, Seal, Session, SigningPlan, Writer, coverage::Profile},
};
use ckb_types::core::TransactionView as Tx;
use std::{collections::BTreeSet, io::Write};

pub(super) const GENESIS: &str = "0xb1308c5915db1ae2ed1511f83daf95224bbdef11e226d7054b5720b9efee90d5";

#[allow(dead_code)]
pub(super) enum Source<'a> {
    Live(&'a [Key]),
    Saved(&'a Value),
}

fn observe(point: packed::OutPoint, parent: &packed::Transaction) -> Result<Cell> {
    ensure!(point.tx_hash() == parent.calc_tx_hash());
    let i = u32::from(point.index()) as usize;
    Ok(Cell {
        out_point: point,
        output: parent.raw().outputs().get(i).context("parent output")?,
        data: parent.raw().outputs_data().get(i).context("parent data")?.raw_data(),
    })
}

type Check<'a> = dyn Fn(usize, &[u8], &[u8]) -> Result<()> + 'a;
struct Guard<'a> {
    prep: &'a Prep,
    tx: &'a Tx,
    writers: &'a [Writer],
    messages: &'a [[u8; 32]],
    check: &'a Check<'a>,
}
fn proof(tx: &Tx, i: usize) -> Result<Vec<u8>> {
    let raw = tx.witnesses().get(i).context("head")?.raw_data();
    Ok(packed::WitnessArgs::from_slice(&raw)?.lock().to_opt().context("missing proof")?.raw_data().to_vec())
}
impl Authority for Guard<'_> {
    fn authorize(&self, prep: &Prep, unsigned: &Tx, writers: &[Writer]) -> Result<()> {
        ensure!(prep == self.prep && unsigned.data().as_slice() == self.tx.data().as_slice() && writers == self.writers);
        Ok(())
    }
    fn verify(&self, writer: &Writer, r: &Response, candidate: &Tx) -> Result<()> {
        let i = r.request.writer;
        ensure!(self.writers.get(i) == Some(writer) && r.request.message.digest()? == self.messages[i]);
        ensure!(r.seal == proof(candidate, i)?);
        (self.check)(i, &self.messages[i], &r.seal)
    }
    fn verify_final(&self, prep: &Prep, candidate: &Tx) -> Result<()> {
        ensure!(prep == self.prep && candidate.data().raw().as_slice() == self.tx.data().raw().as_slice());
        for (i, msg) in self.messages.iter().enumerate() {
            (self.check)(i, msg, &proof(candidate, i)?)?;
        }
        Ok(())
    }
}

pub(super) fn run(
    deployment: &Value,
    parent: &Value,
    mut tx: Value,
    codes: &[String],
    public: &[Vec<u8>],
    second: bool,
    source: Source<'_>,
) -> Result<(Value, Vec<String>)> {
    let domain = MESSAGE_DOMAIN;
    let file = "signed.json";
    let widths: [u32; 3] = [15815, 7893, 7893];
    let step = usize::from(second);
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let prior: Option<Vec<Value>> = if let Some(root) = std::env::var_os("PRIOR_REVIEWS") {
        let name = format!("{}-step-{step}-sessions.json", file.trim_end_matches(".json"));
        let saved: Vec<Value> = serde_json::from_slice(&fs::read(Path::new(&root).join(name))?)?;
        ensure!(saved.len() == 2 * heads(second).len());
        Some(saved)
    } else {
        None
    };
    let work = dir.join("replay").join(file).join(step.to_string());
    let mut personalization = [0; 16];
    personalization[..domain.len()].copy_from_slice(domain);
    for &(i, group) in heads(second) {
        tx["witnesses"][i] = json!(witness(Some(vec![0; widths[group] as usize])));
    }

    // Reuse the recorded program inventory only. Neither keys nor spend bytes
    // from a previous deployment authorize this run.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let inventory: Value = serde_json::from_slice(&fs::read(root.join("research/deployed-review/receipts").join(file))?)?;
    ensure!(inventory["genesis"] == GENESIS);
    let saved = json!({"genesis":GENESIS,"files":inventory["files"],"code_hashes":inventory["code_hashes"],
                     "sha256":inventory["sha256"],"deployment":{"tx_hash":deployment["tx_hash"]}});
    let (unsigned, evidence) = bundle::build(&work, &saved, parent, &tx, std::str::from_utf8(domain)?, step);
    let prev = packed_tx(&parent["tx"])?;
    let setup = packed_tx(&deployment["tx"])?;
    let cells =
        unsigned.inputs().into_iter().map(|input| observe(input.previous_output(), &prev)).collect::<Result<Vec<_>>>()?;
    let live_cells = cells.iter().map(|c| (c.output.clone(), c.data.clone())).collect::<Vec<_>>();
    let hashes = saved["code_hashes"].as_array().context("code inventory")?;
    let count = hashes.len() / 2;
    for (i, h) in hashes.iter().enumerate() {
        ensure!(&json!(ckb_hash_hex(&setup.raw().outputs_data().get(i).context("code output")?.raw_data())) == h);
    }
    let mut messages = vec![];
    let mut writers = vec![];
    let mut packages = vec![];
    for &(i, group) in heads(second) {
        let script = cells[i].output.lock();
        let approved: packed::Script =
            serde_json::from_value::<ckb_jsonrpc_types::Script>(lock(group, codes, public, true))?.into();
        ensure!(script == approved);
        let code = hashes.iter().position(|h| *h == hex0x(script.code_hash().as_slice())).context("policy")?;
        ensure!(code >= count);
        let verifier = code - count;
        for index in [code, verifier] {
            ensure!(
                unsigned
                    .cell_deps()
                    .into_iter()
                    .any(|d| d.out_point() == packed::OutPoint::new(setup.calc_tx_hash(), index as u32))
            );
        }
        let pkg = Path::new(saved["files"][code].as_str().context("policy path")?).file_stem().unwrap().to_str().unwrap();
        packages.push(pkg);
        let meta: Value = serde_json::from_slice(&fs::read(work.join(format!("{pkg}-build/ordinary.json")))?)?;
        let interface = hex::decode(meta["interface_hash"].as_str().context("interface")?)?.try_into().expect("digest");
        let lock_hash = script.calc_script_hash().unpack();
        let width = widths[group];
        writers.push(Writer {
            owner: cellscript::ckb_blake2b256(&script.args().raw_data()),
            policy: lock_hash,
            verifier: decode_hex(hashes[verifier].as_str().context("verifier")?)?.try_into().expect("digest"),
            replay_context: decode_hex(GENESIS)?.try_into().expect("genesis"),
            interface,
            executable: script.code_hash().unpack(),
            transcript: SigningPlan::Lock { lock_hash, profile: Profile::ResolvedGroup { personalization } },
            seal: Seal { slot: i as u32, offset: 0, placeholder: width, minimum: width, maximum: width },
            after: Default::default(),
        });
        messages.push(message(parent, &tx, i)?);
    }
    let check = |i: usize, msg: &[u8], seal: &[u8]| verify(heads(second)[i].1, public, msg, seal);
    let mut responses: Vec<Response> = vec![];
    let mut output = tx.clone();
    let mut rows = vec![];
    for (mode, ev) in ["developer", "architect"].into_iter().zip(&evidence) {
        let live = protocol_bundle_live_resolution_evidence(&unsigned, ev, "ckb_integration_test", GENESIS, &live_cells)?;
        let indices = ev.code_cell_dep_expectations.iter().map(|d| d.transaction_cell_dep_index).collect::<BTreeSet<_>>();
        let deps = indices
            .into_iter()
            .map(|index| {
                let point = unsigned.cell_deps().get(index as usize).context("dep")?.out_point();
                Ok(Dep { transaction_cell_dep_index: index, root: observe(point, &setup)?, dep_group_members: vec![] })
            })
            .collect::<Result<Vec<_>>>()?;
        let checked = protocol_bundle_dependency_resolution_evidence(&unsigned, ev, &live, &deps)?;
        let prep = protocol_bundle_ready_to_sign_evidence(&unsigned, ev, &live, &checked)?;
        let guard = Guard { prep: &prep, tx: &unsigned, writers: &writers, messages: &messages, check: &check };
        let start = || Session::with_inputs(&guard, &prep, &unsigned, &cells, writers.clone());
        let mut stale = cells.clone();
        stale[0].data = ckb_types::bytes::Bytes::from_static(b"stale");
        ensure!(Session::with_inputs(&guard, &prep, &unsigned, &stale, writers.clone()).is_err());
        let mut session = start()?;
        let ready = session.ready()?;
        ensure!(ready.len() == writers.len() && start()?.finish().is_err());
        let mut accepted = vec![];
        for request in ready {
            let i = request.writer;
            let group = heads(second)[i].1;
            let digest = request.message.digest()?;
            ensure!(digest == messages[i] && request.predecessors.is_empty());
            let RequestTranscript::Lock(coverage) = &request.transcript else { bail!("missing scope") };
            ensure!(coverage.group_inputs[0] == i);
            let seal = if mode == "developer" {
                match source {
                    Source::Live(keys) => sign(group, keys, &digest)?,
                    Source::Saved(saved) => first(saved, i)?.lock().to_opt().context("saved proof")?.raw_data().to_vec(),
                }
            } else {
                let other = &responses[i];
                ensure!(
                    request.session != other.request.session
                        && request.descriptor == other.request.descriptor
                        && request.transcript == other.request.transcript
                );
                ensure!(session.submit(other.clone()).is_err());
                other.seal.clone()
            };
            rows.push(json!({"step":step,"mode":mode,"package":packages[i],"request":request,
                            "policy":writers[i],"transaction":ev.raw_transaction_hash,"bundle":ev.bundle_hash}));
            output["witnesses"][i] = json!(witness(Some(seal.clone())));
            let response = Response { request, seal };
            // Relocating the source tree changes metadata provenance. All
            // portable fields must match and the old response must fail.
            if let Some(records) = &prior {
                let mut previous = records[rows.len() - 1].clone();
                let saved =
                    Response { request: serde_json::from_value(previous["request"].clone())?, seal: response.seal.clone() };
                ensure!(previous["bundle"] != ev.bundle_hash && saved.request.session != response.request.session);
                ensure!(session.submit(saved).is_err());
                previous["bundle"] = json!(ev.bundle_hash);
                previous["request"]["session"] = json!(response.request.session);
                ensure!(previous == *rows.last().unwrap(), "portable request changed");
            }
            let mut changed = response.clone();
            let RequestTranscript::Lock(scope) = &mut changed.request.transcript else { unreachable!() };
            scope.updates.swap(0, 1);
            let before = session.candidate().data();
            ensure!(session.submit(changed).is_err());
            let mut invalid = response.clone();
            *invalid.seal.last_mut().context("empty proof")? ^= 1;
            ensure!(session.submit(invalid).is_err() && session.candidate().data().as_slice() == before.as_slice());
            session.submit(response.clone())?;
            ensure!(session.submit(response.clone()).is_err());
            accepted.push(response);
        }
        let restored: Vec<Response> = serde_json::from_slice(&serde_json::to_vec(&accepted)?)?;
        let reversed = start()?.resume(restored.into_iter().rev())?.finish()?;
        let final_tx = session.finish()?;
        ensure!(
            reversed.data().as_slice() == final_tx.data().as_slice()
                && final_tx.data().as_slice() == packed_tx(&output)?.as_slice()
        );
        responses = accepted;
    }
    let mut log = fs::OpenOptions::new().create_new(true).write(true).open(work.join("sessions.json"))?;
    writeln!(log, "{}", serde_json::to_string_pretty(&rows)?)?;
    Ok((output, messages.iter().map(|m| hex0x(m)).collect()))
}
