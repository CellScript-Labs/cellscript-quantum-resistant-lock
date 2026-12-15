# SLH-DSA guest read replay

This [CellScript #145](https://github.com/CellScript-Labs/CellScript/issues/145)
experiment uses the [pinned shared observer](https://github.com/CellScript-Labs/cellscript-mldsa-falcon/tree/0cba0ce902d9bdf4027884cb47128b0fa7e4d5f2/research/guest-reads-v17)
with this repository's [driver](driver.rev), [application](../checked-v17/translation.rev),
[programs](../checked-v17/programs.sha256) and [signed receipts](receipts/signed.json).
The input scripts and verifier run unmodified on CKB. The observation
takes place in a second local CKB-VM replay with resolved inputs.

The [summary](receipts/summary.json) covers four confirmed spends on the
two arms of one private-chain deployment. The six successful Lock groups
exercise a mixed SHA2/SHAKE threshold and individual keys. Twelve damaged
signature or changed-message cases reach the verifier and fail. Two
missing-Lock controls have the same expected exit with different read
schedules. The direct verifier reads the message and emits a diagnostic.
The translated policy stops after the length and two table offset reads,
before exec. Only the first control has a complete message reconstruction.
The observer checks the final Script read on successful verification.

For each delivered seal, the observer reads the authority header, flags
and key bytes, skips each present signature, then checks the normalized
policy under `ckb-sphincs+-sct` against the resolved Lock. It rebuilds
MessageAll under `ckb-sphincs+-msg` from the ordered bytes returned by
the VM. [guest.jsonl](receipts/guest.jsonl) records the expected verifier
and its actual execution separately, including the transcript, cycle
count and exit. [chunks.jsonl](receipts/chunks.jsonl) records the sources,
framing and payload hashes. [coverage.jsonl](receipts/coverage.jsonl)
and [verified.json](receipts/verified.json) bind the independent checker
and both generated SDKs to the successful groups. The experiment observes
the syscall boundary. It makes no claim about internal hash-state writes
or production equivalence.

## Replay

Use full clones of this repository and `cellscript-mldsa-falcon`. Set
`MLDSA_REPO` to the latter's absolute path if it is outside the sibling
directory. It must contain the exact commit in [observer.rev](observer.rev).
Only the test code and compiler pin are exported from that revision.

With Node 22, the pinned Rust toolchains, GNU patch and sha256sum,
set `CELLSCRIPT_REPO` to a clean absolute checkout at
[compiler.rev](compiler.rev) and `CELLC` to its absolute native compiler
path. Use [reference.sh](../../scripts/reference.sh) or set
`REFERENCE_DIR` to the absolute directory containing the pinned
`upstream.elf`. Run `./research/guest-reads-v17/replay.sh`. It compares
all five result files byte for byte. Add `--archive` for the earlier
checked-v17 receipts. For a fresh private-chain deployment use `--fresh`
with absolute `CKB_REPO` and `CKB_BIN` paths at [node/ckb.rev](../../node/ckb.rev).
`SAVE_TRACES=1` also emits expanded event commitments in the new results
directory. The shared observer documents the event format and scope.
