# SLH-DSA threshold signing groups with frozen witnesses

## 0.40 signed replay

The rotation and return preserve the deployed policy and every signed byte. Both modes reject all six stale commitments. The 15,848-byte group witness remains a raw slot outside the native entry decoder. The signed-admission CI job fetches the two pinned dependencies and runs the full replay.

## Scope

The same policy ELF serves two distinct Lock groups in one rotation. The first group requires two of three signatures and includes the required key. A different policy signs the return. Each [transaction](evidence.json) uses the [signed deployment](../../docs/signed.json). The [development compiler](compiler.rev) and [generated SDKs](check.mjs) reproduce the actual policy artifacts and preserve each complete signed transaction. Developer and Architect check separate evidence. The original verifier still performs the cryptographic checks.

| Trial | Operation | Witness bytes in order | Signed transaction bytes |
| --- | --- | --- | ---: |
| SHA2-128s and SHAKE-128s | Rotation | 15,848 / 7,926 / 23 / 15 | 24,246 |
| SHA2-128s and SHAKE-128s | Return | 7,926 / 16 | 8,271 |

The rotation groups have inputs [0, 2] and [1]. Each first witness is a table with a policy-specific Lock field, five input-type bytes and an explicitly present empty output-type field. The continuation at 2 belongs only to the first group. Both groups cover the extra bytes at 3 under their own signed messages. The single-input return has a new extra witness at 1. The [signature transcript](../../docs/WITNESS.md) controls these reads.

### What the builder checks

The [harness](src/main.rs) resolves each input against its actual parent, checks both the upstream and translated ELFs, binds each deployment and groups the inputs by the complete Lock. Recipe keeps the continuation in its physical position. ProtocolBundle treats every slot as frozen, including the tables. A single packer supplies each complete record. That assignment confers no signing authority. The original programs and their raw signatures remain in the verification path.

The programs require zero generated entry bytes. Large records never need to fit inside a native action argument. The policies use bounded reads on the group witness. Each has 34 ProofPlan records, zero strict issues, four inferred context reads and one EXEC operation. The external verifier remains a separate trust assumption. Do not infer signing coverage solely from those four reads.

Each mode rejects 6 individual changes under stale commitments and rejects a Recipe rebound to the upstream code. Each independently reproduces the approved bytes. The [receipt test](../../node/src/receipts.rs) separately checks the real signatures, output data, dependency identities and expected refusals. Each trial includes three rotation controls and four return controls per arm. The evidence reuses the original transactions and adds no new verdict cases.

## Reproduce

Use a full clone, Node 22.18 or newer with npm and the [project prerequisites](../../README.md#reproduce). From the repository root, run

```sh
./research/mixed-bundle/replay.sh
```

The [default build](../../docs/DEFAULT.md) uses the [compiler](compiler.rev) and [SDK](sdk.rev) pinned here. The replay regenerates and compares the checked transactions.
