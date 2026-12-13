# Wallet review of SLH-DSA

Build `cellc` from the CellScript commit in [compiler.rev](compiler.rev).
Use Node 22.18 or later and a checkout containing [fixtures.rev](fixtures.rev).
Run from the repository root with an absolute compiler path.

```sh
CELLC=/absolute/path/to/cellc research/wallet-coverage/replay.sh
```

The script exports the source and signed evidence at the pinned revision to
a temporary directory. It builds the policy Lock with both assurance
settings, checks byte equality, verifies the independent artifact and
generates a TypeScript package from each sidecar. No RPC server or network
access is needed. The local serializer packs the RPC records and locates
the previous outputs by OutPoint. The package computes the signing digest
with `reviewResolvedLockMessage`.

[Signed replay](../resolved-group/repeat/) supplies the Rust coverage rows
and both sets of committed transactions. The profile uses the recorded
personalization padded to 16 bytes with zeroes. The test checks the digest,
descriptor, packed hash, input group, omissions, update count and exact
head seal length. Changing a seal changes the packed hash while preserving
the digest and descriptor. Changing resolved input data changes the digest.
A mismatched OutPoint must stop the review.

6 Lock profiles from 4 transactions matched. All 18 controlled changes to the head seal, input data or OutPoint produced the expected results in each mode.

This is a host review of historical transactions. Their original binaries,
node results and signature checks remain attached to the original studies.
A live wallet must authenticate the previous outputs and select the signer
and profile independently. This test supplies neither chain provenance for
arbitrary RPC data nor an on-chain verifier.
