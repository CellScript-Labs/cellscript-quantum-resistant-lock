use super::*;
use ckb_testtool::ckb_types::core::ScriptHashType;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
enum Change {
    Signed,
    InvalidSignature,
    OtherKeyHash,
    BadHeader,
    Unsigned,
    Extra,
    MissingLock,
    NoDelegate,
    OneOfTwo,
    MissingFirst,
    ZeroThreshold,
    ShakeSigned,
    FirstAndLast,
    FirstAndMiddle,
    NoRequiredKey,
    BelowThreshold,
    InvalidShakeSignature,
    TwoWide,
    AfterUnsigned,
    BadId,
    MissingSlot,
    Malformed,
    EmptyLock,
    TruncatedKey,
    TruncatedSignature,
    InvalidBeforeTail,
    BadArgs,
    HeaderBeforeArgs,
}

fn digest(personal: &[u8], data: &[u8]) -> [u8; 32] {
    blake2b_simd::Params::new().hash_length(32).personal(personal).hash(data).as_bytes().try_into().unwrap()
}

type SignFn<'a> = &'a dyn Fn(&[u8; 32]) -> Vec<u8>;

struct Key<'a> {
    flag: u8,
    public: Vec<u8>,
    sign: SignFn<'a>,
}

fn run(program: &[u8], verifier: Option<&[u8]>, change: Change, keys: &[Key<'_>]) -> Value {
    use Change::*;
    let mut ctx = Context::new_with_deterministic_rng();
    let code = ctx.deploy_cell(Bytes::copy_from_slice(program));
    let mut builder = TransactionBuilder::default().cell_dep(packed::CellDep::new_builder().out_point(code.clone()).build());
    if let Some(data) = verifier.filter(|_| change != NoDelegate) {
        let dep = ctx.deploy_cell(Bytes::copy_from_slice(data));
        builder = builder.cell_dep(packed::CellDep::new_builder().out_point(dep).build());
    }
    // Keep the first ten fixtures byte-for-byte identical. Index 3 is
    // their historical unsigned placeholder. The mixed set uses real keys.
    let (mut header, records): ([u8; 4], &[(usize, bool)]) = match change {
        TwoWide => ([128, 2, 2, 2], &[(0, true), (1, true)]),
        AfterUnsigned => ([128, 0, 1, 2], &[(0, false), (1, true)]),
        ShakeSigned => ([128, 1, 1, 1], &[(2, true)]),
        FirstAndLast | InvalidShakeSignature => ([128, 1, 2, 3], &[(0, true), (1, false), (2, true)]),
        FirstAndMiddle => ([128, 1, 2, 3], &[(0, true), (1, true), (2, false)]),
        NoRequiredKey => ([128, 1, 2, 3], &[(0, false), (1, true), (2, true)]),
        BelowThreshold => ([128, 1, 2, 3], &[(0, true), (1, false), (2, false)]),
        OneOfTwo | MissingFirst => ([128, 1, 1, 2], &[(0, change == OneOfTwo), (3, false)]),
        _ => ([128, 1, 1, 1], &[(0, change != Unsigned)]),
    };
    if matches!(change, BadHeader | HeaderBeforeArgs) {
        header[0] = 0;
    }
    if change == ZeroThreshold {
        header[2] = 0;
    }
    let mut binding = header.to_vec();
    for &(i, _) in records {
        binding.push(keys[i].flag);
        binding.extend(&keys[i].public);
    }
    let mut args = digest(b"ckb-sphincs+-sct", &binding).to_vec();
    if change == OtherKeyHash {
        *args.last_mut().unwrap() ^= 1;
    }
    if matches!(change, BadArgs | HeaderBeforeArgs) {
        args.pop();
    }
    let lock = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, Bytes::from(args)).unwrap();
    let input = packed::CellOutput::new_builder().lock(lock.clone()).capacity(50_000_000_000u64).build();
    let prev = packed::OutPoint::new_builder().tx_hash([0x21u8; 32].pack()).build();
    let data = Bytes::from_static(b"post-quantum fixture");
    ctx.create_cell_with_out_point(prev.clone(), input.clone(), data.clone());
    let raw = builder
        .input(packed::CellInput::new_builder().previous_output(prev).build())
        .output(input.clone())
        .output_data(data.pack())
        .build();

    // One input, absent input_type and output_type, no other witnesses.
    let mut transcript = raw.hash().as_slice().to_vec();
    transcript.extend(input.as_slice());
    transcript.extend((data.len() as u32).to_le_bytes());
    transcript.extend(&data);
    transcript.extend([0u8; 8]);
    let message = digest(b"ckb-sphincs+-msg", &transcript);
    let mut bytes = header.to_vec();
    if change == Unsigned {
        bytes[1] = 0;
    }
    for &(i, present) in records {
        let key = &keys[i];
        bytes.push(key.flag + u8::from(present));
        bytes.extend(&key.public);
        if present {
            let mut sig = (key.sign)(&message);
            if matches!(change, InvalidSignature | InvalidBeforeTail) || (change == InvalidShakeSignature && i == 2) {
                sig[0] ^= 1;
            }
            bytes.extend(sig);
        }
    }
    match change {
        Extra | InvalidBeforeTail => bytes.push(0),
        BadId => bytes[4] = 120,
        EmptyLock => bytes.clear(),
        TruncatedKey => bytes.truncate(6),
        TruncatedSignature => {
            bytes.pop();
        }
        _ => (),
    }
    let witness = packed::WitnessArgs::new_builder().lock((change != MissingLock).then(|| Bytes::from(bytes)).pack()).build();
    let tx = match change {
        MissingSlot => raw,
        Malformed => raw.as_advanced_builder().witness(Bytes::from_static(b"short").pack()).build(),
        _ => raw.as_advanced_builder().witness(witness.as_bytes().pack()).build(),
    };
    let limit = 3_500_000_000;
    let result = ctx.verify_tx(&tx, limit);
    let group = cost_trace::measure(&ctx, &tx, &lock, ScriptGroupType::Lock, limit);
    assert_eq!(group.status, "measured", "{:?}", group.unavailable_reason);
    let accept = matches!(change, Signed | TwoWide | AfterUnsigned | OneOfTwo | ShakeSigned | FirstAndLast | FirstAndMiddle);
    assert_eq!(result.is_ok(), accept, "{change:?}: {result:?}");
    assert_eq!(group.exit_code == Some(0), accept);
    let delegated = verifier.is_some()
        && (accept
            || matches!(
                change,
                InvalidSignature
                    | OtherKeyHash
                    | InvalidShakeSignature
                    | Extra
                    | BelowThreshold
                    | EmptyLock
                    | TruncatedKey
                    | TruncatedSignature
                    | InvalidBeforeTail
                    | BadArgs
            ));
    assert_eq!(group.vms.len(), if delegated { 2 } else { 1 });
    assert_eq!(group.authoritative_cycles, group.stepped_cycles);
    let mut generations = vec![];
    for (i, vm) in group.vms.iter().enumerate() {
        let elf = if i == 0 { program } else { verifier.unwrap() };
        assert_eq!(vm.program_sha256, hex::encode(Sha256::digest(elf)));
        assert_eq!(vm.generation, i as u64);
        generations.push(json!({"generation":i,"sha256":vm.program_sha256,"elf_bytes":elf.len(),
            "code_cell_shannons":(elf.len() as u64+61)*100_000_000,"stack_bytes":vm.observed_stack_bytes,"touched_bytes":vm.touched_guest_page_bytes,
            "instructions":vm.instructions.values().sum::<u64>(), "ecalls":vm.syscalls.values().sum::<u64>()}));
    }
    json!({"exit":group.exit_code,"group_cycles":group.authoritative_cycles,"generations":generations,
        "signing_digest":hex::encode(message),"script_hash":hex::encode(lock.calc_script_hash().as_slice()),
        "witness_vector_bytes":tx.data().witnesses().as_slice().len(),
        "witness_payload_bytes":tx.data().witnesses().into_iter().map(|w|w.raw_data().len()).sum::<usize>(),
        "witness_digest":hex::encode(Sha256::digest(tx.data().witnesses().as_slice())),"tx_bytes":tx.data().as_slice().len()})
}

#[test]
fn signed_lock_replay() {
    use Change::*;
    let built = cellscript::compile_path_with_executable_surface_policy(
        "policy",
        cellscript::CompileOptions { target: Some("riscv64-elf".into()), target_profile: Some("ckb".into()), ..Default::default() },
        Some(cellscript::CompileEntryScope::Lock("unlock".into())),
        cellscript::ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap();
    built.validate().unwrap();
    let translated = cellscript::strip_vm_abi_trailer(&built.artifact_bytes);
    let original = std::fs::read("target/upstream.elf").unwrap();
    let runtime = serde_json::to_value(&built.metadata.runtime).unwrap();
    let verifier = &runtime["trusted_external_verifiers"][0];
    assert_eq!(verifier["code_hash"], hex::encode(ckb_testtool::ckb_hash::blake2b_256(&original)));
    assert_eq!(verifier["compiler_proves_internal_semantics"], false);
    // Public deterministic test vectors. Never use these seeds for funds.
    use fips205::{
        slh_dsa_sha2_128s::KG,
        traits::{KeyGen, SerDes, Signer},
    };
    let (public, key) = KG::keygen_with_seeds(&[1; 16], &[2; 16], &[3; 16]);
    let (middle, middle_key) = KG::keygen_with_seeds(&[4; 16], &[5; 16], &[6; 16]);
    let (last, last_key) = fips205::slh_dsa_shake_128s::KG::keygen_with_seeds(&[7; 16], &[8; 16], &[9; 16]);
    let keys = [
        Key { flag: 98, public: public.into_bytes().to_vec(), sign: &|d| key.try_sign(d, &[], false).unwrap().to_vec() },
        Key { flag: 98, public: middle.into_bytes().to_vec(), sign: &|d| middle_key.try_sign(d, &[], false).unwrap().to_vec() },
        Key { flag: 110, public: last.into_bytes().to_vec(), sign: &|d| last_key.try_sign(d, &[], false).unwrap().to_vec() },
        Key { flag: 110, public: vec![0x32; 32], sign: &|_| unreachable!("unsigned historical record") },
    ];
    let mut rows = vec![];
    for (change, exit) in [
        (Signed, 0),
        (OneOfTwo, 0),
        (InvalidSignature, -1),
        (OtherKeyHash, 75),
        (BadHeader, 41),
        (ZeroThreshold, 41),
        (Unsigned, 42),
        (MissingFirst, 43),
        (Extra, 44),
        (MissingLock, 73),
        (ShakeSigned, 0),
        (FirstAndLast, 0),
        (FirstAndMiddle, 0),
        (NoRequiredKey, 43),
        (BelowThreshold, 42),
        (InvalidShakeSignature, -1),
    ] {
        eprintln!("{change:?} original");
        let a = run(&original, None, change, &keys);
        assert_eq!(a["exit"], exit, "{change:?}");
        eprintln!("reference exit {}", a["exit"]);
        eprintln!("{change:?} translated");
        let b = run(translated, Some(&original), change, &keys);
        assert_eq!(b["exit"], a["exit"], "{change:?}");
        assert_eq!(a["tx_bytes"].as_u64().unwrap() + 37, b["tx_bytes"]);
        assert_ne!(a["signing_digest"], b["signing_digest"]);
        rows.push(json!({"case":change,"upstream":a,"cellscript":b}));
    }
    let missing = run(translated, Some(&original), NoDelegate, &keys);
    let data = json!({"pairs":rows,"missing_delegate":missing});
    std::fs::write("target/policy.json", serde_json::to_string_pretty(&data).unwrap() + "\n").unwrap();
    let recorded = std::fs::read_to_string("docs/policy.json").unwrap();
    assert_eq!(serde_json::from_str::<Value>(&recorded).unwrap(), data);
}

#[test]
fn all_parameter_sets_and_ordering() {
    use Change::*;
    use fips205::traits::{KeyGen, SerDes, Signer};
    let elf = std::fs::read("target/artifacts/policy.elf").unwrap();
    let parent = cellscript::strip_vm_abi_trailer(&elf);
    let original = std::fs::read("target/upstream.elf").unwrap();
    let mut rows = vec![];
    let mut compare = |name: &str, case, keys: &[Key<'_>], expected| {
        let a = run(&original, None, case, keys);
        assert_eq!(a["exit"], expected, "{name}: {case:?}");
        let b = run(parent, Some(&original), case, keys);
        assert_eq!(a["exit"], b["exit"], "{name}: {case:?}");
        assert_eq!(a["tx_bytes"].as_u64().unwrap() + 37, b["tx_bytes"]);
        for field in ["witness_vector_bytes", "witness_payload_bytes"] {
            assert_eq!(a[field], b[field]);
        }
        if case == TwoWide {
            assert!(a["witness_payload_bytes"].as_u64().unwrap() > 65536);
        }
        rows.push(json!({"parameter":name,"case":case,"upstream":a,"cellscript":b}));
    };
    // Deterministic public test seeds. Each arm signs its own dependency list.
    macro_rules! vector {
        ($family:ident, $id:literal, $seed:literal) => {{
            use fips205::$family::{KG, N};
            let (pk, sk) = KG::keygen_with_seeds(&[$seed; N], &[2; N], &[3; N]);
            (pk.into_bytes().to_vec(), move |d: &[u8; 32]| sk.try_sign(d, &[], false).unwrap().to_vec(), $id << 1)
        }};
    }
    macro_rules! single {
        ($family:ident,$id:literal) => {{
            let (public, sign, flag) = vector!($family, $id, 1);
            compare(stringify!($family), Signed, &[Key { flag, public, sign: &sign }], 0);
        }};
    }
    single!(slh_dsa_sha2_128f, 48);
    single!(slh_dsa_sha2_128s, 49);
    single!(slh_dsa_sha2_192f, 50);
    single!(slh_dsa_sha2_192s, 51);
    single!(slh_dsa_sha2_256f, 52);
    single!(slh_dsa_sha2_256s, 53);
    single!(slh_dsa_shake_128f, 54);
    single!(slh_dsa_shake_128s, 55);
    single!(slh_dsa_shake_192f, 56);
    single!(slh_dsa_shake_192s, 57);
    single!(slh_dsa_shake_256f, 58);
    single!(slh_dsa_shake_256s, 59);
    let (pk1, sign1, f1) = vector!(slh_dsa_sha2_256f, 52, 4);
    let (pk2, sign2, f2) = vector!(slh_dsa_shake_192f, 56, 5);
    let keys = [Key { flag: f1, public: pk1, sign: &sign1 }, Key { flag: f2, public: pk2, sign: &sign2 }];
    compare("mixed", TwoWide, &keys, 0);
    compare("mixed", AfterUnsigned, &keys, 0);
    let (public, sign, flag) = vector!(slh_dsa_sha2_128f, 48, 6);
    let keys = [Key { flag, public, sign: &sign }];
    for (case, code) in [
        (BadId, 40),
        (MissingSlot, 71),
        (Malformed, 72),
        (EmptyLock, -1),
        (TruncatedKey, -1),
        (TruncatedSignature, -1),
        (InvalidBeforeTail, -1),
        (BadArgs, 75),
        (HeaderBeforeArgs, 41),
    ] {
        compare("slh_dsa_sha2_128f", case, &keys, code);
    }
    let report = json!({"pairs":rows});
    std::fs::write("target/parameters.json", serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    assert_eq!(report, serde_json::from_slice::<Value>(&std::fs::read("docs/parameters.json").unwrap()).unwrap());
}
