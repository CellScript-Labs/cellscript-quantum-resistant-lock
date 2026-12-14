# Quantum Resistant Lock Scripts evidence · 2026-12-12

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/blob/cc76f1002a54dda51d2c4a54d69edac8c9bbb2dd/docs/EQUIVALENCE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

This page describes the earlier isolated predicate. See the [signed Lock comparison](POLICY.md) for original-ELF evidence.

## Reference and coverage

[Upstream revision](https://github.com/nervosnetwork/quantum-resistant-lock-script/tree/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71) · [Entry source](https://github.com/nervosnetwork/quantum-resistant-lock-script/blob/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71/crates/ckb-fips205-utils/src/lib.rs) · [Entry history](https://github.com/nervosnetwork/quantum-resistant-lock-script/commits/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71/crates/ckb-fips205-utils/src/lib.rs)

The selected repository includes several parameter families and testnet deployments. The chosen family uses 32-byte public keys and 7,856-byte signatures.

The selected SLH-DSA multisig envelope admits SHA2-128s and SHAKE-128s records. It checks the four-byte header, required signer prefix, exact signature count, per-record sizes and complete consumption of the Lock field in WitnessArgs.

The upstream includes Rust FIPS 205, C and hybrid paths, a SPHINCS+ submodule, ckb-c-stdlib and script assembly tooling. A parameter identifier alone does not select an interchangeable deployment.

## Experiment

Run `./scripts/check.sh` on Linux x86-64. The pinned compiler is `1f465296`, Rust is 1.97.1. Cargo.lock selects ckb-testtool 1.1.1, ckb-script 1.1.0 and ckb-vm 0.24.14. [The fixture](../tests/replay.rs) constructs deterministic cells, code dependencies and witnesses. It checks whole-transaction Script verification and independently replays the selected Type group. Reports require equal scheduler and traced cycles and exits, and verify the exact executing ELF by SHA-256. Each group has one VM and a 100,000,000-cycle measurement ceiling.

This is a CellScript-only predicate experiment. Expected verdicts come from reading the named upstream branch. Original-ELF results are absent. The fixture uses an auxiliary Type group to exercise these rules, and always-success Locks for isolation. Synthetic input and output counts refer to the selected group. Script verification here excludes node-level capacity balance, signature and deployment checks.

[Recorded rows](measurements.json) contain 10 cases with 3 expected accepts and 7 expected rejections. The test checks all rows against the tracked results. The CellScript source has 28 physical lines excluding blanks and full-line comments. Source length does not measure development time.

| Program | ELF bytes | Code cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CellScript | 2584 | 2645 | 63879 | 116263 | 1632 | 12288 |

The stack measurement is maximum displacement after argv setup. Touched memory counts distinct 4 KiB guest pages including initialization and syscalls. Neither is host RSS or a worst-case bound. The code cell estimate uses CKB occupied capacity for the measured bytes, a Lock with 20 argument bytes and no Type. It excludes transaction fees and upgrade infrastructure. The measurements cover only the listed inputs. A relative speed or size comparison requires the matching original program.

## Acceptance boundary

Only two parameter sets within 65,536 bytes are exercised. A present signature can be arbitrary data in this test. Message generation, script-argument hashing, cryptographic verification, hybrid paths and all other parameter sets are outside the claim.

The independent checker admits structural artifact evidence. Strict ProofPlan issue counts are metadata checks. Review context reads, lifecycle effects and process effects in `target/artifacts/*.elf.meta.json`. No Developer or Architect ProtocolBundle acceptance, signed node run, production authorization, audit or mainnet identity is claimed. A new ELF can change the code hash, Script group identity, dependency path and signing message. A synthetic script hash is fixture-specific. See the [handover checklist](HANDOVER.md).
