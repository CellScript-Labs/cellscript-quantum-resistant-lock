# CellScript feedback · Quantum Resistant Lock Scripts

## Dynamic EXEC index in proof summaries · Medium · Open

Run `./scripts/check.sh` at 1f465296 and search `target/artifacts/policy.elf.meta.json` for `exec-process-replacement:CellDep#0`. The [signed comparison](docs/policy.json) demonstrates a second execution generation for the verifier at index 1. Its index depends on the runtime search. The expected summary preserves this dependence. Represent a dynamic operand explicitly alongside the hash binding. See the [Fiber case](https://github.com/CellScript-Labs/cellscript-fiber/blob/main/CELLSCRIPT_FEEDBACK.md). Execution still checks the correct hash.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/policy.json) for the [translated entry](policy/src/main.cell). For example, `BadHeader` returns 41 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 10 verdicts agree, but 6 of 8 rejections have different numbers. Distinguish the threshold policy from the SLH-DSA verifier. A shared invalid-signature exit does not describe a failure in the parent.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 5 | `BadHeader` | 41 | 5 |
| 6 | `ZeroThreshold` | 41 | 5 |
| 7 | `Unsigned` | 42 | 5 |
| 8 | `MissingFirst` | 43 | 5 |
| 9 | `Extra` | 44 | 5 |
| 10 | `MissingLock` | 73 | 67 |
