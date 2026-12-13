# Resolving each signer from packed inputs

The SHA2-128s and SHAKE-128s policies include a mixed two-of-three threshold. The 15,815-byte and 7,893-byte lock payloads have the same type-field framing. The complete first witness of the threshold group occupies 15,848 bytes.

The [first replay](coverage.jsonl) uses the [authoring v16 receipts](../authoring-v16/signed/).
The [second replay](repeat/coverage.jsonl) uses new isolated deployments and
fresh local test keys. Both use the same executable hashes. Each set has
6 signer records across 4 signed spends with 14 expected refusals.
The original and translated arms have distinct OutPoints and code hashes.
Compare each digest to its own transaction. The [driver](driver.rev) runs
both arms on CKB 0.207.0 and checks all recorded VM cycle counts and exits.

## Why the two groups have different messages

Both signers cover all resolved inputs, but only one covers the
continuation in slot 2. The leading group consists of inputs 0 and 2.
The other begins at input 1. Both cover the extra witness after the
three inputs. The return has one input and one extra. Each first
witness contains a five-byte input type and a present empty output
type. Their encoded field lengths are nine and four bytes before the
outer little-endian lengths. Removing the empty field changes the
signing message. Removing the entire lock field leaves the message
unchanged and changes the complete transaction commitment.

The [checker comparison](coverage.rs) resolves Cells from the VM by
OutPoint independently of the protocol encoder. It requires the digest
to agree with both the reference computation and saved value. The original
harness verifies signatures and runs the actual Locks. Per signer the
checks vary the personalization, an observed datum, an OutPoint, the
output type, the seal and the extra. The rotation also varies the
continuation and the other signer's head in isolation.

These are read-only checks. The application selects the verifier,
domain and deployment. The original cryptographic verifier checks
authorization. A successful digest comparison cannot grant write
permission or certify the entire protocol.

## Reproduction

Use Node 22.18 or newer, a full clone, a CellScript checkout containing
[the checker revision](compiler.rev) and the reference prerequisites
from [the original trial](../authoring-v16/signed/). Set CELLC to the
absolute path of cellc built at that revision. The script compiles the
v16 sources, checks their executable, EffectFacts and ProofPlan identities
and uses [the locked Rust dependencies](node.lock). REFERENCE_DIR may
point to an existing directory of verified reference ELFs.

```sh
./scripts/prepare.sh --node
./scripts/reference.sh
research/resolved-group/replay.sh /path/to/CellScript
research/resolved-group/replay.sh /path/to/CellScript --repeat
CKB_BIN=/path/to/ckb research/resolved-group/replay.sh /path/to/CellScript --fresh
```

The first two commands after preparation compare every record byte for
byte. The final command writes new public receipts under COVERAGE_CACHE.
The local integration binary must match the pinned CKB source revision.
