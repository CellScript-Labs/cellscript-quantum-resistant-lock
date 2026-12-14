// SPDX-License-Identifier: MIT
//! Rebuild signed policy groups with the original external programs and signing formats.
use cellscript::{
    package::{
        Lockfile, PackageManager, ResolutionOptions,
        frozen_interface::{EntrySelection, compile_module, compile_ordinary_module},
    },
    protocol_bundle::{
        check_compiled_protocol_bundle_file, check_protocol_bundle_file,
        recipe::{Recipe, RecipeRole},
    },
};
use cellscript_ckb_adapter::{materialize_compiled_protocol_bundle_report, materialize_protocol_bundle_report};
use ckb_types::{packed, prelude::*};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};

fn hash(bytes: &[u8]) -> String {
    format!("0x{}", hex::encode(cellscript::ckb_blake2b256(bytes)))
}
fn decode(x: &Value) -> Vec<u8> {
    hex::decode(x.as_str().unwrap().strip_prefix("0x").unwrap()).unwrap()
}
fn number(x: &Value) -> u64 {
    u64::from_str_radix(x.as_str().unwrap().strip_prefix("0x").unwrap(), 16).unwrap()
}
fn point(x: &Value) -> Value {
    json!({"index":number(&x["index"]),"tx_hash":x["tx_hash"]})
}
fn write(path: &Path, data: &Value) {
    fs::write(path, serde_json::to_string_pretty(data).unwrap() + "\n").unwrap()
}
fn freeze(path: &Path, network: &Value, package: &str) {
    fs::create_dir_all(path.join("src")).unwrap();
    fs::copy(format!("{package}/src/main.cell"), path.join("src/main.cell")).unwrap();
    let genesis = network["genesis_hash"].as_str().unwrap();
    let manifest = fs::read_to_string(format!("{package}/Cell.toml")).unwrap();
    fs::write(
        path.join("Cell.toml"),
        format!("{manifest}\n[environments.dev]\nchain_id = \"ckb_integration_test\"\ngenesis_hash = \"{genesis}\"\n"),
    )
    .unwrap();
    let mut manager = PackageManager::new(path);
    let manifest = manager.read_manifest().unwrap();
    let options = ResolutionOptions { environment: Some("dev".into()), offline: true, ..Default::default() };
    manager.resolve_dependencies_with_options(&options).unwrap();
    let mut lock = Lockfile::new();
    lock.package.source_hash = Some(cellscript::package::registry::compute_source_hash(path).unwrap());
    lock.merge_resolution(&manager, &manifest, &options).unwrap();
    lock.write_to_root(path).unwrap();
}

const FAMILIES: &[(&str, &str)] = &[("signed", "ckb-sphincs+-msg")];
fn main() {
    let mut records = Vec::new();
    for &(family, domain) in FAMILIES {
        let saved: Value = serde_json::from_slice(&fs::read(format!("docs/{family}.json")).unwrap()).unwrap();
        let network = json!({"chain_id":"ckb_integration_test","genesis_hash":saved["genesis"]});
        let work = &Path::new("target/mixed-review").join(family);
        let files = saved["files"].as_array().unwrap();
        let count = files.len() / 2;
        assert_eq!(files.len(), 2 * count);
        let mut packages = Vec::new();
        for idx in 0..count {
            let reference = files[idx].as_str().unwrap();
            assert!(reference.starts_with("target/upstream"));
            let original = fs::read(reference).unwrap();
            assert_eq!(hash(&original), saved["code_hashes"][idx]);
            assert_eq!(format!("0x{}", hex::encode(Sha256::digest(&original))), saved["sha256"][idx]);
            let package = Path::new(files[count + idx].as_str().unwrap()).file_stem().unwrap().to_str().unwrap();
            assert!(package.starts_with("policy"));
            packages.push(compile(work, package, count + idx, &network, &saved));
        }
        for idx in 0..2 {
            records.push(review(work, &saved, &network, &packages, family, domain, idx));
        }
    }
    write(Path::new("target/mixed-review/evidence.json"), &json!(records));
}
fn compile(work: &Path, package: &str, code: usize, network: &Value, saved: &Value) -> Vec<Value> {
    let pkg = work.join(package);
    let work = &work.join(format!("{package}-build"));
    fs::create_dir_all(work).unwrap();
    freeze(&pkg, network, package);
    let path = pkg.canonicalize().unwrap();
    let root = camino::Utf8Path::from_path(&path).unwrap();
    let entry = EntrySelection::Lock("unlock".into());
    let module = compile_ordinary_module(root, "dev", Default::default(), entry.clone()).unwrap();
    let independent = compile_module(root, "dev", Default::default(), entry).unwrap();
    let [elf, metadata, record, map] = independent.bundle();
    assert_eq!(elf, fs::read(format!("target/artifacts/{package}.elf")).unwrap());
    assert_eq!(hash(elf), saved["code_hashes"][code]);
    assert_eq!(module.artifact(), elf);
    assert_eq!(format!("0x{}", hex::encode(Sha256::digest(elf))), saved["sha256"][code]);
    fs::write(work.join("lock.elf"), elf).unwrap();
    fs::write(work.join("metadata.json"), metadata).unwrap();
    fs::write(work.join("record.json"), record).unwrap();
    fs::write(work.join("map.json"), map).unwrap();
    write(&work.join("ordinary.json"), &serde_json::to_value(module.metadata()).unwrap());
    let meta = serde_json::to_value(module.metadata()).unwrap();
    let expected = json!(["exec"]);
    assert_eq!(meta["locks"][0]["effects"]["process_ops"], expected);
    let verifiers = meta["runtime"]["trusted_external_verifiers"].as_array().unwrap();
    assert_eq!(verifiers.len(), 1);
    for v in verifiers {
        assert_eq!(v["compiler_proves_internal_semantics"], false);
        assert_eq!(
            format!("0x{}", v["code_hash"].as_str().unwrap()),
            saved["code_hashes"][code - saved["files"].as_array().unwrap().len() / 2]
        );
    }
    let strict = cellscript::proof_plan::soundness::check_metadata(module.metadata(), true);
    assert_eq!(strict.issue_count, 0, "{strict:?}");
    let mut descriptors = vec![];
    for (name, file) in [("developer", "ordinary.json"), ("architect", "metadata.json")] {
        let status = Command::new(std::env::var("SDK_CLI").unwrap())
            .current_dir(work)
            .args(["gen-builder", "--metadata", file, "--target", "typescript", "--output", &format!("{name}-sdk")])
            .status()
            .unwrap();
        assert!(status.success());
        let prefix = format!("{package}-build");
        let mut item = json!({"id":"lock","package_coordinate":module.package_coordinate(),"lock_node_id":module.lock_node_identity(),
            "entry":{"kind":"lock","name":"unlock"},"script_role":"lock",
            "files":{"artifact":"lock.elf","metadata":file,"builder_manifest":format!("{name}-sdk/cellscript-builder-manifest.json")},
            "deployment":{"network":network,"artifact_hash":hex::encode(cellscript::ckb_blake2b256(elf)),"script":null,
            "code_cell_dep":{"out_point":{"tx_hash":null,"index":code},"dep_type":"code"}}});
        if name == "developer" {
            item["compiled_source"] = json!({"package":package,"environment":"dev"});
        } else {
            item["files"]["lowering_record"] = json!("record.json");
            item["files"]["source_map"] = json!("map.json");
        }
        for path in item["files"].as_object_mut().unwrap().values_mut() {
            *path = json!(format!("{prefix}/{}", path.as_str().unwrap()));
        }
        descriptors.push(item);
    }
    descriptors
}

fn cell(tx: &Value, i: usize) -> Value {
    let out = &tx["outputs"][i];
    let data = &tx["outputs_data"][i];
    let packed: packed::CellOutput = serde_json::from_value::<ckb_jsonrpc_types::CellOutput>(out.clone()).unwrap().into();
    let commitment = hash(&[packed.as_slice(), &decode(data)].concat());
    json!({"cell_commitment":commitment,"capacity":number(&out["capacity"]),"lock":out["lock"],"type":out["type"],"data":data})
}

fn review(work: &Path, saved: &Value, network: &Value, packages: &[Vec<Value>], family: &str, domain: &str, idx: usize) -> Value {
    let stage = if idx == 0 { "rotation" } else { "return" };
    let receipt = &saved["cellscript"][idx];
    let parent = if idx == 0 { &saved["deployment"] } else { &saved["cellscript"][0] };
    assert_eq!(parent["status"]["status"], "committed");
    assert_eq!(receipt["status"]["status"], "committed");
    let tx = &receipt["tx"];
    let original: packed::Transaction = serde_json::from_value::<ckb_jsonrpc_types::Transaction>(tx.clone()).unwrap().into();
    let id = format!("0x{}", hex::encode(original.calc_tx_hash().as_slice()));
    assert_eq!(receipt["tx_hash"], id);
    let mut cells = Vec::new();
    let count = packages.len();
    let ins = if idx == 0 { vec!["first", "second", "continuation"] } else { vec!["first"] };
    let groups = if idx == 0 { 2 } else { 1 };
    assert_eq!(original.raw().inputs().len(), ins.len());
    for i in 0..ins.len() {
        let prev = point(&tx["inputs"][i]["previous_output"]);
        let parent_index = if idx == 0 { 2 * count + 3 + i } else { 0 };
        assert_eq!(prev["index"], parent_index);
        assert_eq!(prev["tx_hash"], parent["tx_hash"]);
        assert_eq!(number(&tx["inputs"][i]["since"]), 0);
        let mut item = cell(&parent["tx"], parent_index);
        item["out_point"] = prev;
        item["since"] = json!(0);
        cells.push(item);
    }
    if idx == 0 {
        assert_eq!(cells[0]["lock"], cells[2]["lock"]);
        assert_ne!(cells[0]["lock"], cells[1]["lock"]);
    }
    let mut recipe = json!({"roots":ins,"actions":{}});
    let mut artifacts = [vec![], vec![]];
    let mut roles = vec![];
    let mut policies = vec![];
    let mut dep_ids = vec![];
    for (i, &name) in ins.iter().enumerate() {
        let owner = if i == 2 { "first" } else { name };
        let script = &cells[i]["lock"];
        assert_eq!(script["hash_type"], "data2");
        roles
            .push(json!({"name":name,"artifact":owner,"location":"input","index":i,"ownership":"shared-read","expected_lock":script}));
        let mut action = json!({"inputs":["spend"]});
        if i == 0 {
            action["outputs"] = json!(["destination"]);
        }
        if i < groups {
            let code = saved["code_hashes"].as_array().unwrap().iter().position(|h| *h == script["code_hash"]).unwrap();
            assert!(code >= count);
            let policy = code - count;
            if !dep_ids.contains(&code) {
                dep_ids.extend([code, policy]);
            }
            policies.push(saved["files"][code].clone());
            action["entry"] = json!({"entry":{"kind":"lock","name":"unlock"},"location":"input","port":"spend","script_role":"lock","script":script});
            for (mode, dst) in artifacts.iter_mut().enumerate() {
                let mut item = packages[policy][mode].clone();
                item["id"] = json!(name);
                item["deployment"]["script"] = script.clone();
                item["deployment"]["code_cell_dep"]["out_point"]["tx_hash"] = saved["deployment"]["tx_hash"].clone();
                dst.push(item);
            }
        }
        recipe["actions"][name] = action;
    }
    let plan = serde_json::from_value::<Recipe>(recipe.clone()).unwrap().plan().unwrap();
    let inputs = plan.bind_inputs(ins.iter().zip(cells).map(|(n, c)| (RecipeRole::new(*n, "spend"), c)).collect()).unwrap();
    let outputs = plan.bind_outputs([(RecipeRole::new("first", "destination"), cell(tx, 0))].into()).unwrap();
    assert_eq!(outputs[0]["capacity"], (2999 - idx as u64) * 100_000_000);
    let deps: Vec<_> = tx["cell_deps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| json!({"out_point":point(&d["out_point"]),"dep_type":d["dep_type"]}))
        .collect();
    assert_eq!(deps.len(), dep_ids.len());
    for (dep, expected) in deps.iter().zip(dep_ids) {
        assert_eq!(dep["out_point"]["tx_hash"], saved["deployment"]["tx_hash"]);
        assert_eq!(dep["out_point"]["index"], expected);
        assert_eq!(dep["dep_type"], "code");
    }
    let mut slots = vec![];
    let mut claims = vec![];
    let mut sizes = vec![];
    assert_eq!(original.witnesses().len(), ins.len() + 1);
    for (i, w) in original.witnesses().into_iter().enumerate() {
        let raw = w.raw_data();
        sizes.push(raw.len());
        let layout = if i < groups {
            let table = packed::WitnessArgs::from_slice(&raw).unwrap();
            assert!(!table.lock().to_opt().unwrap().raw_data().is_empty());
            assert_eq!(table.input_type().to_opt().unwrap().raw_data().len(), 5);
            assert!(table.output_type().to_opt().unwrap().raw_data().is_empty());
            format!("WitnessArgs({}:lock,input_type,output_type)", policies[i])
        } else if i == ins.len() {
            "raw-extra".into()
        } else {
            "group-continuation".into()
        };
        let abi = hash(layout.as_bytes());
        let digest = hash(&raw);
        slots.push(json!({"raw":{"bytes":tx["witnesses"][i],"schema_hash":abi,"commitment":digest}}));
        claims
            .push(json!({"name":format!("pack-{i}"),"artifact":if i==1 && groups==2 {"second"}else{"first"},"field":"raw","index":i,
            "ownership":"exclusive-write","abi":abi,"value_commitment":digest,"signing_domain":domain}));
    }
    let mut data = json!({"schema":"cellscript-protocol-bundle-input-v1","network":network,
        "transaction":{"version":0,"inputs":inputs,"outputs":outputs,"cell_deps":deps,"header_deps":[],"witnesses":slots,
        "fee_policy_hash":hash(b"one-ckb-fee"),"change_policy_hash":hash(b"exact-outputs")},"roles":roles,"witnesses":claims});
    for (mode, items) in ["developer", "architect"].into_iter().zip(artifacts) {
        data["artifacts"] = json!(items);
        write(&work.join(format!("{stage}-{mode}.json")), &data);
        for index in 0..slots.len() {
            let mut changed = data.clone();
            let raw = &mut changed["transaction"]["witnesses"][index]["raw"]["bytes"];
            *raw = json!(format!("{}00", raw.as_str().unwrap()));
            let probe = work.join("changed.json");
            write(&probe, &changed);
            let error = if mode == "developer" {
                check_compiled_protocol_bundle_file(&probe).err().unwrap()
            } else {
                check_protocol_bundle_file(&probe).err().unwrap()
            };
            assert!(error.message.contains(&format!("witness[{index}].raw_bytes does not match")), "{error:?}");
        }
    }
    let developer = check_compiled_protocol_bundle_file(&work.join(format!("{stage}-developer.json"))).unwrap();
    let architect = check_protocol_bundle_file(&work.join(format!("{stage}-architect.json"))).unwrap();
    assert_eq!(developer.status, "ok", "{:?}", developer.conflicts);
    assert_eq!(architect.status, "ok", "{:?}", architect.conflicts);
    plan.check_compiled_projection(&developer.bundle).unwrap();
    plan.check_bundle(&architect.bundle).unwrap();
    let dev = serde_json::to_vec(&developer).unwrap();
    let arch = serde_json::to_vec(&architect).unwrap();
    assert!(materialize_protocol_bundle_report(&dev).is_err());
    assert!(materialize_compiled_protocol_bundle_report(&dev, &architect.bundle_hash).is_err());
    let (a, da) = materialize_compiled_protocol_bundle_report(&dev, &developer.bundle_hash).unwrap();
    let (b, db) = materialize_protocol_bundle_report(&arch).unwrap();
    assert_eq!(a.data().as_slice(), original.as_slice());
    assert_eq!(b.data().as_slice(), original.as_slice());
    assert_eq!(da.fee_shannons, 100_000_000);
    assert_eq!(db.fee_shannons, 100_000_000);
    assert_eq!(da.raw_transaction_hash, id);
    assert_eq!(db.raw_transaction_hash, id);
    let mut wrong = recipe.clone();
    wrong["actions"]["first"]["entry"]["script"]["code_hash"] = saved["code_hashes"][0].clone();
    let incorrect = serde_json::from_value::<Recipe>(wrong).unwrap().plan().unwrap();
    assert!(incorrect.check_compiled_projection(&developer.bundle).is_err());
    assert!(incorrect.check_bundle(&architect.bundle).is_err());
    json!({"trial":family,"step":stage,"transaction":id,"bytes":original.as_slice().len(),"sha256":hex::encode(Sha256::digest(original.as_slice())),
        "recipe":recipe,"developer":da.artifact_assurance,"architect":db.artifact_assurance,"witness_bytes":sizes,"policies":policies,
        "signing_domain":domain,"stale_commitments_rejected_per_mode":slots.len(),"wrong_script_rejected":true,"lock_groups":groups})
}
