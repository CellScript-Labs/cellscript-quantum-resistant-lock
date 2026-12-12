# Signed Lock comparison

The [CellScript Lock](../policy/src/main.cell) checks the supported policy and locates the [original Lock](https://github.com/nervosnetwork/quantum-resistant-lock-script/blob/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71/contracts/sphincs-all-in-one-lock/src/main.rs) by its CKB data hash. It uses the trusted EXEC binding in [Cell.toml](../policy/Cell.toml). The original ELF executes all its checks again including public key binding, transcript generation and signature verification. This design measures the overhead of an additional policy check. The cryptographic implementation remains external. No reduction in verifier cost is assumed.

The parent checks 32-byte Script arguments and a bounded WitnessArgs.lock field of at most 65,536 bytes. It reads the 0x80 header, required prefix length, exact threshold, key count, flags, record sizes and trailing-byte condition. It admits SHA2-128s and SHAKE-128s records. The signed cases use SHA2-128s. The one-of-two case includes an unsigned SHAKE-128s record. Its public-key bytes participate in the argument commitment.

The [builder](../scripts/reference.sh) uses the upstream Rust-only target, Cargo.lock, Rust 1.85.1 with llvm-tools-preview, target C via Zig 0.14.1 and release mode with debug assertions. The rebuilt ELF has SHA-256 `3fcbdee57018f81195c60bf3948dcf97844a98eeb1fd9c8df126dfb98cab1722`. It differs from the [distribution checksum](https://github.com/nervosnetwork/quantum-resistant-lock-script/blob/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71/checksums.txt). No deployment identity is assumed. The host signer uses fips205 0.4.1 with the same empty signing context as the Rust verifier.

## Measurement

Run `./scripts/check.sh` with the [README tools](../README.md). The [test](../tests/support/signed.rs) constructs one resolved input, one equivalent output and one WitnessArgs. Signing uses public deterministic test seeds. Each side commits to its own transaction hash, serialized input Cell, length-prefixed data and two empty optional witness fields. Changing the Lock hash and adding one 37-byte CellDep changes the digest. The harness signs each side independently.

Whole-transaction Script verification and selected Lock measurements use a 3.5 billion cycle ceiling. The test checks program digests for each VM generation, the verifier hash in metadata and `compiler_proves_internal_semantics = false`. There is an additional missing-verifier control. See [all rows](policy.json) and [host and memory definitions](EQUIVALENCE.md). Stack and touched pages are per generation. The separately deployed verifier retains its full code capacity. The new parent uses an additional code Cell.

Two signatures succeeded and eight cases were rejected on both sides. The invalid signature reached the verifier and exited with -1 on both sides. This measured result differs from the declared Fips205Verify discriminant 74. The changed key hash returned 75. The other six cases exited in the policy with different codes from Rust. Nineteen parent ProofPlan records had zero strict findings.

| Implementation | Code bytes | Code Cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust verifier | 222392 | 222453 | 41552876 | 65924318 | 250560 | 1724416 |
| Added parent | 5040 | 5101 | | | 1824 | 16384 |
| Both stages | 227432 | 227554 | 43581050 | 41593404 | | |

Successful group cycles rose by 4.88% in aggregate. The signatures differ with the message and the verifier cost varies across signatures. This difference includes both effects. Reject totals are particularly sensitive to the extra-byte case, where the parent stops before signature verification.

Other parameter sets, larger multisig payloads and the C and hybrid variants remain outside the signed comparison. This replay covers local Script execution. Neither signed node inclusion nor Developer and Architect composition acceptance has been established.
