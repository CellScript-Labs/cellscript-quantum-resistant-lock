# Quantum Resistant Lock Scripts in CellScript

[Earlier signed replay on 0.40](research/checked-v17/) covers 2 entries and 41 proof records in each admission mode. Both modes passed 13 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 default build](docs/DEFAULT.md)** · 39 paired numeric exits match, including 20 rejections. [Signed SDK replay](research/mixed-bundle/)

[Signing checkpoints](research/checkpoint-review/) · Both SDKs reproduced six SLH-DSA requests and the packed transactions after each approval. The two signer orders agreed on the final bytes.

[Signing session v5](research/resolved-session/) · 6 generated SDK reviews matched the signed messages. Both signer orders produced identical transactions.

[Resolved group messages](research/resolved-group/) · Two sets of 6 signer records distinguish absent and present-empty fields and check non-adjacent group coverage.

[Native reimplementation and interoperability](docs/NATIVE.md) · New deployments prioritize equivalent authority, business outcomes and asset flows. Existing clients and Cells retain their protocol-specific requirements.

**[Frozen signature groups](research/mixed-bundle/)** · Both ProtocolBundle modes reproduce two signed transactions, including a 15,848-byte first witness. The original verifier remains responsible for signatures.

**Experimental research.** The signed VM study covers all 12 SHA2 and SHAKE parameter sets, including mixed policies. Four signed spends were confirmed on a pinned local node. Do not use these artifacts to control funds.

**[0.40 Failure ABI experiment](research/failure-abi/)** · 16/16 paired verdicts and numeric exits agree, including 11 rejections. The current default preserves those exits and the order of signature checks.

| Reference | Identity |
| --- | --- |
| Original project | [nervosnetwork/quantum-resistant-lock-script](https://github.com/nervosnetwork/quantum-resistant-lock-script) at [`082c0a19ce4e0b2c0b00f7b46f423f59a30afc71`](https://github.com/nervosnetwork/quantum-resistant-lock-script/tree/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71) |
| Original authors | Cryptape and Nervos Network, including Xuejie Xiao, Joii and xjd · [Full upstream history](https://github.com/nervosnetwork/quantum-resistant-lock-script/commits/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71) |
| Upstream license | MIT, copyright 2023 Cryptape |
| New implementation | [MIT](LICENSE) · [Attribution and scope](NOTICE.md) |
| Compiler | [CellScript `ff66ab05`](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d), Edition 2027, authoring v17 |

## Maintainer Invitation

This repository is an independent CellScript implementation of the original protocol, developed as part of the CellScript Grand Translation Programme.

We warmly invite the original authors and maintainers to claim this implementation, contribute to its development, or take over its long-term maintenance. Should the original team wish to adopt the project, we would be happy to arrange maintainer access, hand over maintenance responsibilities and, where mutually agreed, transfer the repository to their preferred GitHub organisation.

We would also be happy to continue supporting the implementation through improvements to CellScript, its compiler and associated developer tools.

Until such an arrangement is established, this repository remains an independent research implementation. It does not imply endorsement by or affiliation with the original protocol team.

## What runs today

[Witness handling and review](docs/WITNESS.md) · [Recorded layouts](docs/witness.json)

[Lock policy](policy/src/main.cell) · [Node receipts and replay](docs/SIGNED_NODE.md) · [Signed comparison](docs/POLICY.md) · [Initial predicate study](docs/EQUIVALENCE.md) · [Feedback](CELLSCRIPT_FEEDBACK.md)

The parent checks the header and unsigned prefix, then delegates to the complete original Lock in signature order. The verifier remains a trusted external dependency. The [extended suite](docs/parameters.json) includes an 85,658-byte witness. The reference is the upstream Rust implementation.

## Reproduce

Use a full Git clone and Node 22.18 or newer with npm for the signed SDK replay.

On Linux x86-64, install Git, Bash, Rust via rustup, curl, xz, Clang, LLVM tools and standard build tools. The first run needs network access.

```bash
rustup toolchain install 1.97.1 --profile minimal
rustup toolchain install 1.85.1 --profile minimal --component llvm-tools-preview --target riscv64imac-unknown-none-elf
./scripts/reference.sh
cargo run --locked
cargo test --locked --test replay --test witness --test failure_abi_evidence
```

The reference script prepares pinned source dependencies. The next two commands build the programs and run the paired tests. No sibling CellScript checkout is required. The build writes RISC-V ELF, metadata, lowering records and source maps to `target/artifacts` and passes all four to the independent checker. The replay writes `target/measurements.json` and checks it against the [recorded rows](docs/measurements.json). See [handover notes](docs/HANDOVER.md) before changing a pin.

The default check also replays the saved node spends and rejection controls in CKB-VM. Run `./scripts/node.sh` for fresh signatures and a disposable chain after following the [node setup](docs/SIGNED_NODE.md).
