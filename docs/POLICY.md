# Signed Lock comparison

> Historical study at the [earlier revision](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/blob/cc76f1002a54dda51d2c4a54d69edac8c9bbb2dd/docs/POLICY.md). Use the [default measurements and signed replay](DEFAULT.md) for the current build.

The [CellScript Lock](../policy/src/main.cell) checks the supported policy and locates the [original Lock](https://github.com/nervosnetwork/quantum-resistant-lock-script/blob/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71/contracts/sphincs-all-in-one-lock/src/main.rs) by its CKB data hash. It uses the trusted EXEC binding in [Cell.toml](../policy/Cell.toml). The original ELF executes all its checks again including public key binding, transcript generation and signature verification. This design measures the overhead of an additional policy check. The cryptographic implementation remains external. No reduction in verifier cost is assumed.

The parent checks 32-byte Script arguments and a bounded WitnessArgs.lock field of at most 65,536 bytes. It reads the 0x80 header, required prefix length, exact threshold, key count, flags, record sizes and trailing-byte condition. It admits SHA2-128s and SHAKE-128s records. The first ten cases use SHA2-128s signatures. The one-of-two case includes an unsigned SHAKE-128s record. Its public-key bytes participate in the argument commitment.

The [builder](../scripts/reference.sh) uses the upstream Rust-only target, Cargo.lock, Rust 1.85.1 with llvm-tools-preview, target C via Zig 0.14.1 and release mode with debug assertions. The rebuilt ELF has SHA-256 `055d01a0ec2a1ad0123be3f607c771af0e704f5d51a64ae419b63bf94f032e4d`. It differs from the [distribution checksum](https://github.com/nervosnetwork/quantum-resistant-lock-script/blob/082c0a19ce4e0b2c0b00f7b46f423f59a30afc71/checksums.txt). No deployment identity is assumed. The host signer uses fips205 0.4.1 with the same empty signing context as the Rust verifier.

## Measurement

Run `./scripts/check.sh` with the [README tools](../README.md). The [test](../tests/support/signed.rs) constructs one resolved input, one equivalent output and one WitnessArgs. Signing uses public deterministic test seeds. Each side commits to its own transaction hash, serialized input Cell, length-prefixed data and two empty optional witness fields. Changing the Lock hash and adding one 37-byte CellDep changes the digest. The harness signs each side independently.

Whole-transaction Script verification and selected Lock measurements use a 3.5 billion cycle ceiling. The test checks program digests for each VM generation, the verifier hash in metadata and `compiler_proves_internal_semantics = false`. There is an additional missing-verifier control. See [all rows](policy.json) and [host and memory definitions](EQUIVALENCE.md). Stack and touched pages are per generation. The separately deployed verifier retains its full code capacity. The new parent uses an additional code Cell.

Five transactions succeeded and eleven were rejected on both sides. The invalid signature reached the verifier and exited with -1 on both sides. This measured result differs from the declared Fips205Verify discriminant 74. The changed key hash returned 75. Eight cases exited in the policy with different codes from Rust. Both damaged signatures returned -1. Nineteen parent ProofPlan records had zero strict findings.

| Implementation | Code bytes | Code Cell CKB | Accept cycles, sum | Reject cycles, sum | Peak stack bytes | Peak touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust verifier | 222248 | 222309 | 183274067 | 146269419 | 250560 | 1724416 |
| Added parent | 5040 | 5101 | | | 1824 | 16384 |
| Both stages | 227288 | 227410 | 179149313 | 101700681 | | |

Successful group cycles fell by 2.25% in aggregate. The signatures differ with the message and the verifier cost varies across signatures. This difference includes both effects. Reject totals are particularly sensitive to the extra-byte case, where the parent stops before signature verification.

## Mixed authorization

The first ten [rows](policy.json) match the prior corpus exactly. The six added rows use a real SHAKE-128s key and two independent SHA2-128s keys. The mixed header is `80 01 02 03`. The first key is mandatory. Both first-and-last and first-and-middle signatures satisfy the threshold. Signing with the middle and last keys misses the required prefix. Signing with the first key alone misses the threshold. Every present and absent record contributes its unsigned flag and public key to the argument hash. A damaged signature on the final SHAKE key still reaches the external verifier.

| Added case | Original cycles | Both stages | Original exit | Translated exit |
| --- | ---: | ---: | ---: | ---: |
| SHAKE only | 39,684,209 | 38,499,822 | 0 | 0 |
| First and last | 58,042,569 | 57,310,682 | 0 | 0 |
| First and middle | 41,470,889 | 41,440,079 | 0 | 0 |
| Missing required key | 517,514 | 16,092 | 43 | 5 |
| Below threshold | 21,681,476 | 26,503 | 42 | 5 |
| Invalid SHAKE signature | 59,838,763 | 57,821,794 | -1 | -1 |

The [node experiment](SIGNED_NODE.md) independently exercises the mixed threshold, an independent SHA2 group and a SHAKE return. Other parameter sets, payloads above 65,536 bytes, the C and hybrid variants and Developer and Architect composition acceptance remain open.

## Historical comparison

The [first CI run with the signed cases](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/actions/runs/48959915661) stopped at the verifier identity check. Rust retained checkout-specific source paths in panic messages. Remapping the workspace prefix to `/quantum` in addition to the Cargo prefix produced identical original ELF bytes in two separate checkout roots. The [prior local corpus](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/blob/80d468e7e605147c4fd6389a6c35cdb6ed5e3741/docs/policy.json) used another code hash, hence different signed digests. Aggregate success cycles increased by 4.88% in that run. They fell by 4.94% over the corresponding two accepts after remapping. This sign reversal illustrates why two signed cases cannot establish the cost of the policy in isolation.
