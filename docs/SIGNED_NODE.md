# Signed SLH-DSA transactions

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/blob/cc76f1002a54dda51d2c4a54d69edac8c9bbb2dd/docs/SIGNED_NODE.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

The [saved trial](signed.json) uses [CKB 0.207.0](https://github.com/nervosnetwork/ckb/commit/f7fa4436737756f97a24e254f22c13a36316ecea) on the local integration chain. This is the Rust all-in-one verifier with two 128s parameter sets. All translated spends use a CellScript policy and a hash-bound complete upstream verifier. The signatures authenticate spends of the research Locks. The disposable miner uses the integration chain's always-success Lock to deploy and fund the experiment.

## Reproduce

After installing the [build tools](../README.md), run `./scripts/check.sh` for offline receipt replay. The initial dependency fetch requires network access. For a new chain, install Rust 1.95.0, Clang, libclang, CMake, Make, pkg-config, OpenSSL headers and Protobuf tooling, then run `./scripts/node.sh`. The script builds the [pinned node](../node/ckb.rev) unless `CKB_BIN` names an existing matching local build. It writes fresh receipts under `target/devnet.*` and replays those files. No wallet, public network or persistent keys are involved.

The recorded Linux x86-64 executable has SHA-256 `1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b`. Fresh runs record their own digest and use new keys. Check the revision, integration genesis, inputs, witness layout, output rules and control results across runs. Compare exact transaction hashes and cycle values only within one run.

## Spend graph

1. A common setup deploys each ELF as data under the devnet miner Lock. It funds three 1,000 CKB inputs for each arm, with distinct data lengths of three, four and five bytes. The two arms share public keys and use disjoint outpoints. Changing a Lock's code hash or adding a verifier CellDep changes the signed message.
2. The rotation spends all three inputs. Inputs zero and two use the same Lock. Input one forms a separate group. The two groups sign independently. Their output holds 2,999 CKB and the data `rotated` under a third Lock.
3. The return spends this successor, pays 2,998 CKB back to the first policy and writes `return`. Both signed transactions pay a 1 CKB fee. The [live checks](../node/src/chain.rs) use normal transaction pool submission, confirm inclusion and exact witnesses, read live output content and check that inputs are no longer live.

The first group requires two signatures from three keys. The first SHA2-128s key must sign. A second SHA2-128s key is present without a signature. The last key signs using SHAKE-128s. The middle key authorizes the other input group separately. SHAKE-128s authorizes the return. The mixed Lock field is 15,815 bytes, including the four-byte header, three 33-byte key records and two 7,856-byte signatures.

The [transcript](../node/src/transcript.rs) starts with the raw transaction hash. It adds each resolved input Cell and its length-prefixed data, then the serialized optional input and output types of the group's first witness, later witnesses of that group and extra witnesses past the input count. Each variable field after the Cell uses a little-endian u32 length. The first WitnessArgs contains a nonempty input type and a present, empty output type. The later witness for input two and the trailing extension are nonempty. See [host signing and verification](../node/src/authorization.rs).

## Observations

| Step | Original cycles | CellScript plus verifier cycles |
| --- | ---: | ---: |
| Rotation | 81,165,618 | 81,141,897 |
| Return | 37,828,294 | 37,414,721 |

The table uses whole-transaction dry-run cycles confirmed by offline Script replay. It excludes the shared setup. Signatures, outpoints and transaction bytes differ across arms. These observations measure the recorded transactions and do not isolate the compiler's cost.

Each arm includes seven negative dry runs. The rotation changes each group's signature separately and also changes the continuation witness. The return changes the signature, extra witness, Lock presence and output data separately. The six signature failures return −1 on both arms. An absent Lock field returns 73 upstream and 67 under CellScript. Rejected controls are never submitted.

[Offline verification](../node/src/receipts.rs) restores the redacted code cells from the rebuilt binaries, checks hashes and outpoints, reconstructs the two transactions, verifies each signature in host code and executes both accepted and rejected spends in CKB-VM. It checks the expected group, code hash and numeric error on every rejection. Test mutations cover a wrong verifier digest, a signature from the other arm and a removed control. The saved data supports Script replay. Establishing chain inclusion independently requires the fresh node run. Neither Developer and Architect bundle acceptance nor production deployment is claimed.
