# Default build and signed replay

The [compiler pin](https://github.com/CellScript-Labs/CellScript/commit/ff66ab053e07440c522b0b68929be8cb2570d69d) uses Edition 2027, authoring v17.

The [shared policy](../src/main.cell) reads the WitnessArgs and threshold
headers on demand. It checks all twelve upstream SHA2 and SHAKE layouts
without allocating a full signature buffer. The structural action checks
the record sequence, required prefix, threshold and final length. It never
authenticates a signature.

The [spending Lock](../policy/src/main.cell) handles the witness table, header
and unsigned prefix. The first signature transfers control to the pinned
upstream verifier, which checks the full original policy in order. Truncated
slices retain the original program's failure. The script argument commitment
is checked after the signatures. A bad signature followed by excess data
must fail at the signature.

## Results

The [original 16 pairs](policy.json) and [23 additional pairs](parameters.json)
agree on all 39 numerical exits, including 20 rejects. The additional pairs
include all twelve signed parameter sets, a mixed 85,658-byte first witness,
a leading unsigned 256-bit key, invalid identifiers, missing and malformed
witnesses, truncation and competing failures. The [25 structural
fixtures](measurements.json) exercise the diagnostic action separately.
Four [signed node spends](signed.json) use the two 128s variants. All other
parameter sets have VM evidence. The C and hybrid implementations have
separate builds and are outside this Rust comparison.

| Program | Scope | Cycles total / max | Tx B total / max | Witness vector B total / max | Payload B total / max | Instructions total / max | ECALL total / max | Peak stack B | Peak touched B | ELF B | Code CKB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| policy | Rust | 329,543,486 / 59,838,763 | 139,588 / 16,133 | 135,012 / 15,847 | 134,820 / 15,835 | 235,372,653 / 42,043,626 | 190 / 13 | 250,560 | 1,724,416 | 222,248 | 222,309 |
| policy | CellScript + verifier | 333,728,540 / 62,008,208 | 140,180 / 16,170 | 135,012 / 15,847 | 134,820 / 15,835 | 238,933,030 / 43,492,827 | 293 / 26 | 250,560 | 1,724,416 | 228,720 | 228,842 |
| parameters | Rust | 1,467,487,937 / 246,591,472 | 527,916 / 85,956 | 521,340 / 85,670 | 521,072 / 85,658 | 1,030,160,208 / 173,233,574 | 257 / 13 | 342,768 | 1,851,392 | 222,248 | 222,309 |
| parameters | CellScript + verifier | 1,446,749,309 / 242,332,857 | 528,767 / 85,993 | 521,340 / 85,670 | 521,072 / 85,658 | 1,014,930,762 / 170,116,456 | 498 / 26 | 342,768 | 1,851,392 | 228,720 | 228,842 |

Each total / peak includes rejects. Transaction sizes include the extra
37-byte dependency. The two signing digests differ because the transaction
identities differ. Stack and touched memory are maxima per VM generation.
The deployed size includes both images for the translated arm. Individual
VM costs and the missing-verifier control remain in the JSON records.

## Reproduce

Use the [toolchain](../README.md#reproduce) and run these commands from
the repository root.

~~~sh
./scripts/reference.sh
cargo run --locked
cargo test --locked --test replay --test witness --test failure_abi_evidence
cargo test --locked --manifest-path node/Cargo.toml receipts::
~~~

The [earlier SDK replay](https://github.com/CellScript-Labs/cellscript-quantum-resistant-lock/tree/1a31e4e519d5b8b135a267197c8ad173b04a3b38/research/mixed-bundle)
used its own deployment hashes. No production equivalence is claimed.
