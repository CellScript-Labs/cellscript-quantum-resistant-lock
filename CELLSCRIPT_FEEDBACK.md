# CellScript feedback · Quantum Resistant Lock Scripts

## Default build at [246a0694](compiler.rev)

16 paired numeric exits match, including 11 rejections. See the [VM measurements and replay](docs/DEFAULT.md). A policy-level stack measurement omits the original verifier. Use per-generation traces for SLH-DSA and check signer coverage against the deployed Lock.

## High · Signer coverage needs a deployment binding

Both threshold groups use the same deployed policy. The complete Script identity distinguishes the owners.
At 4b653752c the [deployed review](research/deployed-review/) selects
the SDK from each input and checks the external code dependency.
Both modes agree on 6 requests. A stale dependency fails independently
of message equality. Callers remain responsible for the trust anchor.
The Rust profile can now own fields. Reusing an existing resolved-group
profile in this driver requires an explicit clone.


## Authoring v16 · Migration evidence

All 2 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

## Large records and shared signing coverage · High · Verified transport

Run [the mixed bundle replay](research/mixed-bundle/) at `c4a998a86`. The 15,848-byte rotation witness and both 7,926-byte records round-trip in both admission modes without adding entry fields. A five-byte input-type field and a present empty output-type survive intact. The first group owns inputs 0 and 2. The other group begins at 1. Both sign the same extra bytes at 3. The application declares one packing operation for those bytes. Track the signature checks separately for each group. Changing the continuation or the extra has different consequences under the original transcript.

Preserve raw transport and bounded reads in #144. Use the [protocol's actual signing rules](docs/WITNESS.md) under #145. Matching field sizes do not establish a common deployment or signing identity. The two-mode test and original VM replay agree for the archived cases. Automatic derivation of these relationships remains open.

## Dynamic EXEC index in proof summaries · Medium · Open

Run `./scripts/check.sh` at 1f465296 and search `target/artifacts/policy.elf.meta.json` for `exec-process-replacement:CellDep#0`. The [signed comparison](docs/policy.json) demonstrates a second execution generation for the verifier at index 1. Its index depends on the runtime search. The expected summary preserves this dependence. Represent a dynamic operand explicitly alongside the hash binding. See the [Fiber case](https://github.com/CellScript-Labs/cellscript-fiber/blob/main/CELLSCRIPT_FEEDBACK.md). Execution still checks the correct hash.

## Native library feature selection · High · Open

**Compiler** [1f465296](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), package 0.33.0-alpha.2, Rust 1.97.1, Linux x86-64.

A downstream Rust consumer enabling only `vm-runner` with default features disabled fails before compiling the protocol. An isolated empty consumer reproduced 246 compiler errors, including missing imports of base64, clap and colored. The expected outcome is either a working native library or one precise unsupported-feature diagnostic. This repository enables `cli` and `vm-runner` explicitly. CLI integration is a build dependency even when the consumer only needs compilation and VM execution.

See the [unfiled issue candidate and minimal reproducer](https://github.com/CellScript-Labs/cellscript-ickb/blob/main/docs/ISSUE_NATIVE_FEATURES.md). Test the supported library feature combinations in isolation and gate CLI-only imports consistently. The same build configuration is used by all ten initial projects.

### Compiler follow-up · 2026-12-12

The failure remains reproducible on this repository's compiler pin. Local compiler change `af72b53ec` separates the CLI from the native library and adds a standalone VM feature check. A separate Rust consumer with default features disabled compiled with `vm-runner` alone and could reference the compiled ProtocolBundle checker. The native feature matrix and the host build of the WASM feature passed. Recheck at a published revision before retiring the compatibility entry.

## Exit compatibility inventory · Medium · Open

Run `./scripts/check.sh` with compiler `1f465296` and the pinned dependencies. Inspect the [paired observations](docs/policy.json) for the [translated entry](policy/src/main.cell). For example, `BadHeader` returns 41 upstream and 5 in the translation. A client using the upstream numeric error table would need a stable way to distinguish these failures. All 16 verdicts agree. Eight of eleven rejections have different numbers. The missing field also produced the same mismatch in the [node run](docs/SIGNED_NODE.md). Distinguish the threshold policy from the SLH-DSA verifier. A shared invalid-signature exit does not describe a failure in the parent.

Rows below are one-based positions in the paired array. Only differing exits are shown. Preserve the observed number and check the failing condition using the trace and the matching artifact before assigning a business meaning. See the [cross-project SDK issue candidate](https://github.com/CellScript-Labs/cellscript-nervina-dex/blob/2b8dfef792685256ae507d7c6b1dfc1036c25c5c/docs/ISSUE_EXIT_DIAGNOSTICS.md).

| Row | Fixture | Upstream exit | Translated exit |
| ---: | --- | ---: | ---: |
| 5 | `BadHeader` | 41 | 5 |
| 6 | `ZeroThreshold` | 41 | 5 |
| 7 | `Unsigned` | 42 | 5 |
| 8 | `MissingFirst` | 43 | 5 |
| 9 | `Extra` | 44 | 5 |
| 10 | `MissingLock` | 73 | 67 |
| 14 | `NoRequiredKey` | 43 | 5 |
| 15 | `BelowThreshold` | 42 | 5 |

## Personalized message and key commitments · High · Open

Run `./scripts/check.sh` on compiler `1f465296` and compare the [transaction stream](node/src/transcript.rs) and [argument binding](node/src/authorization.rs) with the [parent Lock](policy/src/main.cell). The protocol needs `ckb-sphincs+-msg` and `ckb-sphincs+-sct` as BLAKE2b initialization parameters. The pinned source interface cannot supply these personalizations. The parent must retain the external verifier for both commitments as well as signature verification. The unsigned middle key in the mixed group is still covered by the argument hash.

A bounded ordered byte stream with explicit initialization parameters and machine-readable signing context would let tools reproduce these digests. Keep signature verification as a separate guarantee. See the shared [Co-Build issue candidate and minimal vector](https://github.com/CellScript-Labs/cellscript-cobuild/blob/main/docs/ISSUE_SIGNING_DOMAINS.md) and [node measurements](docs/SIGNED_NODE.md).

## Dynamic EXEC follow-up · 2026-12-12

Local compiler change `79b5b531c` renders `CellDep#$position` in the obligation and ProofPlan. That intermediate build still emitted zero in the numeric projection. A separate VM-only consumer compiled `policy` with fail-closed code generation denied, validated each result and checked the strict proof report. All selected ELF bytes matched the pinned compiler. The change affects review metadata and can change verification identities. The issue remains open on the public pin.

Local compiler `5ee88b677` removes that projection. Metadata schema 80 requires `provenance.index` in every runtime access and uses provenance v2. The independent checker rejects schema 79, a missing selector and a reintroduced top-level `index`. Rebuild proof records and metadata-bound bundles on upgrade. The same VM-only checks passed again with byte-identical ELF output. The public compiler pin and archived evidence remain unchanged.

## Witness layout and signing coverage · Integration review

With compiler `1f465296` and the [pinned reference](upstream.rev) run `cargo test --locked --test witness` after preparing the project. The [inventory](docs/witness.json) covers 4 application transactions and 12 slots, including 4 extras. The paired layouts, Lock and Type group positions and archived fingerprints pass. The branch-specific [witness policy](docs/WITNESS.md) lists signing and trust boundaries. The tests concern this corpus. Generic read coverage, conflicting writers and the signing order for new combinations still need review. Record any divergence with the exact upstream payload, reader, signing transcript and independent replay before assigning a compiler regression.

## ProtocolBundle witness encoding · High for SDK composition · 2026-12-12

With [the pinned compiler](compiler.rev) at `1f465296`, run `cargo test --locked --test witness committed_witness_layouts -- --exact` after dependency preparation. Inspect `/cellscript/0/tx/witnesses/2` in [the signed receipt](docs/signed.json). Expect the builder to preserve the original 23-byte payload. Slot 2 continues the first Lock group. Both that continuation and the extra at slot 3 are covered by the [protocol's signing procedure](docs/WITNESS.md). A table wrapper changes the signed bytes.

The [SDK signing evidence](https://github.com/CellScript-Labs/CellScript/blob/1f465296582894c0269e890a6fd05c8f9fc1e1b8/crates/cellscript-ckb-adapter/src/protocol_bundle.rs#L1170) requires a canonical `WitnessArgs` at each position. In [the local corpus](docs/witness.json), 0 of 4 application transactions round-trip all slots through that codec. The [test](tests/witness.rs) verifies 6 standard tables, 0 raw empty slots and 6 other payloads outside the table codec. The decoder check measures representation only. The [signed study](docs/SIGNED_NODE.md) checks execution.

The [shared issue candidate](https://github.com/CellScript-Labs/cellscript-cobuild/blob/0575c0b5878ed6d2aad435c703999e1086f2e93c/docs/ISSUE_RAW_WITNESSES.md) proposes explicit encoding and byte ownership before signing. Keep the current checks on standard tables and require every unassigned byte to stay fixed. Do not infer a protocol from a decoding failure.

## 0.40 follow-up · observable rejection order

**High impact for protocol compatibility.** The public compiler `1f465296582894c0269e890a6fd05c8f9fc1e1b8` preserved the decision but lost the expected exit in 8 of 11 rejected cases. Replaying the unannotated source on the immediate control and development builds retained those failures. The [mapped trial](research/failure-abi/) on `788968d6f1bdc04d3e7ba85af533309e0ecf8112` restores all 16 selected exits. The upstream programs and fixtures remain pinned. This is an opt-in result for [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143).

Remove the Lock field from a canonical witness, then test too few signatures, an invalid header and surplus data. A bounded decoder should distinguish absence from invalid encoding before allocating its payload, without handing ownership of the raw slot to two writers.

**Performance and maintenance.** The mapped policy adds 1,336 ELF bytes and 1,312 peak stack bytes. The five accepted groups cost 2,021,489 more cycles in total. The group includes verification of changed messages. This result alone cannot attribute the increase to a single header read. The strict no-increase target remains open. Measure each new precondition separately before claiming zero overhead. Use the [commands and raw data](research/failure-abi/README.md) to repeat the comparison. The ordinary build cannot run the development comparison until its compiler is available independently.

The parent accounts for 10835 additional cycles across five successes. The original verifier changes by 2008984 and the scheduler and loader by 1670. The [per-generation comparison](research/failure-abi/README.md#where-the-successful-cycles-went) separates those terms. A group total alone overstates or understates the overhead of the policy.

## 0.40 signed replay · b52e7e278 · Verified scope

Run the [signed study](research/mixed-bundle/) with the pinned compiler and SDK. The rotation and return preserve the deployed policy and every signed byte. Both modes reject all six stale commitments. The 15,848-byte group witness remains a raw slot outside the native entry decoder. This result covers completed transactions. It leaves automatic signing and untested compositions open.

## Dual-mode admission · compiler 48f9aa41b

The [paired SDK replay](research/dual-sdk/) checks the same frozen
transactions against compiled-source and independent admission. Earlier
driver assumptions must follow the measured entry and receipt pin.
The new replay checks both complete proof and effect digests and
preserves the native and external witness boundaries.

### Resolved group type fields require two lengths (P1)

At 836d0300d the general resolved-input review could cover the raw
transaction, all observed Cells and extras. It could not express the
first witness's packed type fields followed by non-adjacent group
continuations. Replace a present empty output type with an absent
one. A payload-only review would report equality. The original
verifier hashes a different message.

[The paired replay](research/resolved-group/) at 7c593a89b checks the
packed type fields with independent little-endian lengths and the exact
Lock group. Every signer digest matches on both deployments of each
family. Keep seal verification and code identity in the application
and deployed verifier.

## P2 · Resolved Lock review in a generated wallet

At CellScript `b833c00f7`, generate a TypeScript builder and try to
reconstruct a signing digest from a packed transaction and its resolved
inputs for SLH-DSA. The packed-span API lacks previous outputs
and the external Lock's witness normalization. Applications had to
duplicate the update order to reproduce the reference digest.

At `758b09883`, run the [wallet replay](research/wallet-coverage/).
The generated `reviewResolvedLockMessage` accepts authenticated input
records and an explicit profile. 6 Lock profiles from 4 transactions matched. All 18 controlled changes to the head seal, input data or OutPoint produced the expected results in each mode.
Keep the independent Rust comparisons when changing serialization or
normalization. Wallets still own the trust decision for resolved cells.

## Medium · Relocating a source tree changes the approval session

At a423151b0 run the [resolved session replay](research/resolved-session/)
from two different directories. The stored source path changes the
metadata hash. The same keys, transaction and policy yield different
bundle hashes and session IDs. The driver now checks every portable request
field and requires the adapter to refuse the old response. All 6 SDK
reviews matched. Document this distinction for wallet storage. Always
reconstruct authority and validate the proof before considering reuse.
