# 0.40 Failure ABI trial · SLH-DSA threshold policy

**16/16 verdicts and signed exit bytes match.** Of 11 rejected pairs, 3 matched the original exit on the control and 11 matched after the migration. These are observations for the archived inputs. Full protocol equivalence remains unproven.

A missing Lock field in a canonical WitnessArgs table returns 73. Threshold, required signers, parameter identifiers and trailing data have separate errors. Reading the header only selects a rejection. The bounded Lock decoder and the original cryptographic verifier still gate success. The supported records use SHA2-128s and SHAKE-128s.

This [opt-in source](source/) tests [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143) against [the baseline](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/tree/cde3fb61ca1b29b3aea9158030037ef6ce3f040f). It retains the upstream reference `082c0a19ce4e0b2c0b00f7b46f423f59a30afc71`. New code is [MIT](../../LICENSE). See [attribution and authorship](../../NOTICE.md).

## Measurements

| Corpus | Arm | Accept | Reject | Accepted cycles | Rejected cycles | ELF B | Stack B | Touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| policy | upstream | 5 | 11 | 183274067 | 146269419 | 222248 | 250560 | 1724416 |
| policy | control | 5 | 11 | 179149313 | 101700681 | 5040 | 1824 | 16384 |
| policy | mapped | 5 | 11 | 181170802 | 102170355 | 6376 | 3136 | 16384 |

Cycles sum the recorded CKB-VM group executions by outcome. ELF size, peak guest stack and maximum touched bytes describe the selected program. Touched pages are a memory proxy. Group cycles include executed dependencies. See the [control](control/), [candidate](candidate/) and [report](report.json) for per-input records, code-cell capacity in shannons, hashes and source sizes. The [locked project](../../Cargo.lock) fixes the VM dependencies. Deployment hashes and signatures may change between arms.

The mapped policy adds 1,336 ELF bytes and 1,312 peak stack bytes. The five accepted groups cost 2,021,489 more cycles in total. The group includes verification of changed messages. This result alone cannot attribute the increase to a single header read. The selected cost comparison misses the [no-increase target](BUDGETS.md).

| Entry | Physical lines | Error identities | Failure records | All proofs | EffectFacts |
| --- | ---: | ---: | ---: | ---: | --- |
| policy | 48 → 61 | 6 | 11 | 21 → 34 | Unchanged |

The compiler control `72c1bc7fa3f55c1218201bde1395682c7289fad6` and the development compiler `788968d6f1bdc04d3e7ba85af533309e0ecf8112` yielded byte-identical replay JSON for unannotated sources. The public baseline uses `1f465296582894c0269e890a6fd05c8f9fc1e1b8`. The mapped comparison includes extra protocol checks. It does not isolate the cost of a constant rejection instruction. Error identities belong to the module. A runtime failure may share an exit byte with a business error.

The [harness](harness.patch) runs the independent artifact checker against ELF, lowering record, source map and metadata. It compares the entry effect sets, error catalogue, proof counts and failure identities with the report and requires zero strict issues for the listed entries. EffectFacts retain context reads, lifecycle operations and process operations. First failure belongs to control flow. Only differential execution checks the observed upstream ordering.

## Where the successful cycles went

| Successful groups | Parent | Original verifier | Scheduler and loading | Total |
| --- | ---: | ---: | ---: | ---: |
| Control | 143908 | 178347720 | 657685 | 179149313 |
| Mapped | 154743 | 180356704 | 659355 | 181170802 |
| Change | 10835 | 2008984 | 1670 | 2021489 |

These are sums over five accepted groups. The [control trace](control/cycles.jsonl) and [mapped trace](candidate/cycles.jsonl) retain generation numbers, program hashes, instruction cycles and synchronous syscall charges. Every observed total, including rejection and missing-delegate controls, reconciles to the corresponding group execution. Generation 0 is the policy parent. Generation 1 is the pinned verifier following EXEC. The scheduler and loader column is the residual after attributing instruction and synchronous syscall cycles. Changed deployment hashes affect signing digests. This split locates work without assigning a cause to every difference.

Run `research/failure-abi/cost.sh /path/to/trial` for each trial directory printed by the replay commands. It applies [trace collection](cost.patch) to the isolated harness, reruns the tests, restores the harness and compares its output with the saved measurements.

## Signed node execution

The trial rotates the authorization and spends it back. Seven paired negative checks agree. Invalid signature results belong to the original verifier. EXEC replaces the parent. No child result is converted to success.

[signed.json](signed.json)

The [node checks](node.patch) use a disposable CKB 0.207.0 chain at [the pinned revision](../../node/ckb.rev). They compare the failing group and signed exit. These counts stay outside the VM sample totals. Each implementation has its own deployment identity. No production deployment is implied.

## Reproduce

Use a full clone including [the baseline commit](baseline.rev) with the [project prerequisites](../../README.md). The public workflow runs the historical program and [archive checks](../../tests/failure_abi_evidence.rs). The following commands also require clean local compiler checkouts. The development revisions were unpublished at measurement time. Use the pins in the report for exact reproduction. A newer checkout is a regression experiment and may fail the byte comparisons.

```sh
research/failure-abi/replay.sh /path/to/control --control
research/failure-abi/replay.sh /path/to/development --candidate
CKB_BIN=/path/to/ckb research/failure-abi/replay.sh /path/to/development --live
```

Each invocation extracts the recorded translation commit under `target/`, applies a checked patch and builds with a separate Cargo target. The control compares the unannotated measurements. The candidate also checks saved node receipts. The live mode collects and verifies new receipts using the mapped programs. Preserve the reported files before cleaning that trial directory.
