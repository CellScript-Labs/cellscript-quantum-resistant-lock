# Quantum Resistant Lock Scripts in CellScript

**Experimental research.** A partial translation with 10 CellScript CKB-VM scenarios. Paired original-binary replay is outstanding. Do not use these artifacts to control funds.

| Reference | Identity |
| --- | --- |
| Original project | [nervosnetwork/quantum-resistant-lock-script](https://github.com/nervosnetwork/quantum-resistant-lock-script) at [`082c0a19ce4e0b2c0b00f7b46f423f59a30afc71`](https://github.com/nervosnetwork/quantum-resistant-lock-script/tree/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71) |
| Original authors | Cryptape and Nervos Network, including Xuejie Xiao, Joii and xjd · [Full upstream history](https://github.com/nervosnetwork/quantum-resistant-lock-script/commits/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71) |
| Upstream license | MIT, copyright 2023 Cryptape |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `1f465296`](https://github.com/CellScript-Labs/CellScript/commit/1f465296582894c0269e890a6fd05c8f9fc1e1b8), Edition 2027, authoring v14 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

The selected SLH-DSA multisig envelope admits SHA2-128s and SHAKE-128s records. It checks the four-byte header, required signer prefix, exact signature count, per-record sizes and complete consumption of the Lock field in WitnessArgs.

[CellScript source](src/main.cell) · [Original entry](https://github.com/nervosnetwork/quantum-resistant-lock-script/blob/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71/crates/ckb-fips205-utils/src/lib.rs) · [Evidence and limits](docs/EQUIVALENCE.md) · [CellScript feedback](CELLSCRIPT_FEEDBACK.md)

Only two parameter sets within 65,536 bytes are exercised. A present signature can be arbitrary data in this test. Message generation, script-argument hashing, cryptographic verification, hybrid paths and all other parameter sets are outside the claim.

## Reproduce

On Linux x86-64, install Git, Bash, Rust via rustup, a C toolchain and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
./scripts/check.sh
```

The script prepares pinned source dependencies locally and runs locked Cargo builds and tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.
