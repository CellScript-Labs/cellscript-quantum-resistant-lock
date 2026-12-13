# Recovering SLH-DSA approvals in signing session v6

This [experiment](checkpoint.patch) applies the [checkpoint API](https://github.com/CellScript-Labs/CellScript/blob/6829f158a4045d6fe302a36e22180d280b538465/docs/CELLSCRIPT_SIGNING_TRANSCRIPT.md#resuming-a-session)
to the [resolved Lock study](../resolved-session/). It retains the
original signing route and all [pinned programs](../authoring-v16/signed/programs.sha256).
The translated route saves a checkpoint after each approved Lock group.

On rotation, inputs 0 and 2 form one group and input 1 forms another.
Both signers can respond immediately. After the first response, the
second writer remains ready. The next checkpoint awaits final verification.
The return transaction has one group.

The Rust driver restores each checkpoint on a fresh preparation. It
rejects rollback to the previous file and reuse of the previous commitment.
It repeats the submissions in reverse order. With two groups the order
changes the checkpoint commitment while preserving the exact final bytes.
The generated SDK reconstructs each intermediate candidate by restoring
zero placeholders only in pending Lock fields. It checks the packed hash,
writer states, coverage and digest in both assurance modes.

## Measurements

On CKB 0.207.0 the two routes together committed 4 spends and rejected
14 controls. The SDKs reproduced 6 requests. The last column gives
the compact JSON size after each submission. Both modes agreed.

| Deployment | Step | Original cycles | Translated cycles | Difference | Checkpoint bytes |
| --- | --- | ---: | ---: | ---: | ---: |
| [SLH-DSA](receipts/signed.json) | [Rotation](receipts/signed-step-0-sessions.json) | 82,941,316 | 83,992,643 | +1,051,327 | 31,948 → 47,834 |
| [SLH-DSA](receipts/signed.json) | [Return](receipts/signed-step-1-sessions.json) | 36,543,132 | 39,470,865 | +2,927,733 | 16,104 |

Every measured translation here cost more cycles. Deployment identities,
inputs and signatures differ. The totals include external verification.
The host saves and checks the checkpoint outside the VM. These samples
cannot isolate its CPU time or predict a fixed cycle difference.

The [receipts](receipts/receipts.sha256) include public transaction proofs
and progress observations. The driver retains the latest checkpoint
commitment in memory. A persistent wallet must protect that value
independently across restarts. The final application verifier and all
active Script groups still have to approve the transaction.

## Reproduction

Use the [upstream build prerequisites](../../README.md), Rust 1.97.1,
Node 22.18 or newer, and full histories for the [driver](driver.rev),
[compiler](compiler.rev) and [SDK](../mixed-bundle/sdk.rev).
Build cellc at the compiler pin. Run from the repository root.

```sh
./scripts/reference.sh
export CELLC=/path/to/CellScript/target/debug/cellc
research/checkpoint-review/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The replay verifies the receipt hashes, reruns the VM and rebuilds the
SDKs. To deploy fresh local instances run `./scripts/prepare.sh --node`,
point `CKB_BIN` at the [pinned executable](../../node/ckb.rev) and
append `--fresh` to the replay command. Output goes to a fresh folder
under `SESSION_CACHE` or `target/checkpoint-review`.
