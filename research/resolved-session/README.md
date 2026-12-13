# SLH-DSA approvals in signing session v5

The [driver](driver.patch) retains the upstream signing route. On the
translated route it constructs an unsigned Recipe and ProtocolBundle
before contacting a signer. The [session](session.rs) checks the actual
input Cells, deployed programs, owner arguments and verifier bindings.
Each signer receives an ordered Lock projection. Host cryptography checks
the returned proof before installation completes and again at release.

One policy and one verifier serve all three owners. The rotation reserves 15,815 bytes for the mixed SHA2 and SHAKE group and 7,893 for the other group. The return uses a separate 7,893-byte SHAKE proof. The complete Lock distinguishes the two keys with equal widths.

On rotation, positions 0 and 2 share a Lock and position 1 starts another
group. Both requests are immediately available. The initial lock payloads
contain only zeros. An input type containing `batch`, a present empty output
type, a raw continuation and an extra witness exercise the framing rules.
The return spends the rotated output with one new group. Restoring the
serialized responses in reverse order must produce the same transaction.

## Results on CKB 0.207.0

The node committed 4 spends across both routes and refused 14 controls.
The VM replay separately checked their outcomes and the cycles of each
successful spend. The generated Developer and Architect SDKs reproduced
6 final requests across the translated spends. Each pair of modes
used the same signatures, coverage and descriptor, with distinct session IDs.

| Deployment | Step and approvals | Upstream cycles | Translated cycles | Difference |
| --- | --- | ---: | ---: | ---: |
| [SLH-DSA](receipts/signed.json) | [Rotation](receipts/signed-step-0-sessions.json) | 82,357,300 | 80,043,577 | -2,313,723 |
| [SLH-DSA](receipts/signed.json) | [Return](receipts/signed-step-1-sessions.json) | 37,828,230 | 37,671,947 | -156,283 |

These totals cover the measured transactions. Different deployment
identities and inputs affect the signatures. Use the pinned program
[hashes](../authoring-v16/signed/programs.sha256) to check guest identity.
The external verifier still executes the cryptographic checks. Session
validation is local work and the cycle counts exclude it. This study
provides no general proof of verifier internals or production readiness.

## Evidence checks

* New trials reproduce all local requests byte for byte at the same source
  path before and after confirmation. Both modes reject stale observations,
  corrupted seals, reordered coverage, duplicates and incomplete release.
  Architect also refuses the Developer response before independent review.
* On a different checkout the absolute source paths change the metadata,
  bundle hash and session ID. The driver requires rejection of the saved
  response and compares all fields except those two local identifiers.
  The proof is checked anew against the locally reconstructed request.
* The [SDK replay](check.mjs) independently packs each signed transaction.
  Editing the excluded signer proof changes the packed hash while keeping
  the digest. Editing the extra witness changes the digest. An inconsistent
  input OutPoint must fail resolution.

## Reproduce

Use Rust 1.97.1, Node 22.18 or newer and the repository's upstream build
prerequisites. Supply the full histories for the [driver](driver.rev),
[compiler](compiler.rev) and [CKB Rust SDK](../mixed-bundle/sdk.rev).
Build the native cellc at the pinned compiler revision.

```sh
./scripts/reference.sh
export CELLC=/path/to/CellScript/target/debug/cellc
research/resolved-session/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

The command verifies the [recorded checksums](receipts/receipts.sha256).
For a fresh local deployment run `./scripts/prepare.sh --node`, set
`CKB_BIN` to the executable at [the pinned revision](../../node/ckb.rev)
and append `--fresh` to the replay command. New evidence goes to a unique
directory under `SESSION_CACHE` or `target/resolved-session`. Fresh keys
and OutPoints change the transactions.
