// SPDX-License-Identifier: MIT
import { readFileSync } from 'node:fs'
import { basename } from 'node:path'
import assert from 'node:assert/strict'
const json = p => JSON.parse(readFileSync(p, 'utf8'))
const [option] = process.argv.slice(2)
assert.ok([undefined, '--records-only'].includes(option))
const evidence = json('research/mixed-bundle/evidence.json')
const profiles = [
  ['signed', 'ckb-sphincs+-msg', 24246, 8271, [15848,7926,23,15], [7926,16]]
]
assert.equal(evidence.length, profiles.length * 2)
const codes = new Set()
for (const [family, domain, rotation, back, slots, smaller] of profiles) {
  const saved = json(`research/failure-abi/${family}.json`)
  const base = `target/mixed-review/${family}`
  for (const [i, receipt] of saved.cellscript.entries()) {
    const {tx} = receipt
    const stage = i === 0 ? 'rotation' : 'return'
    const r = evidence.find(row => row.trial === family && row.step === stage)
    const groups = i === 0 ? 2 : 1
    assert.equal(receipt.status.status, 'committed')
    assert.equal(receipt.messages.length, groups)
    assert.equal(receipt.rejected.length, i === 0 ? 3 : 4)
    assert.ok(receipt.rejected.every(x => x.status === 'rejected' && x.matched_expected))
    assert.equal(r.lock_groups, groups)
    assert.equal(r.policies.length, groups)
    assert.equal(r.signing_domain, domain)
    assert.equal(r.bytes, i === 0 ? rotation : back)
    assert.equal(r.transaction, receipt.tx_hash)
    assert.equal(r.developer, 'compiled-source')
    assert.equal(r.architect, 'independent')
    assert.equal(r.wrong_script_rejected, true)
    assert.equal(r.stale_commitments_rejected_per_mode, tx.witnesses.length)
    assert.deepEqual(r.witness_bytes, i === 0 ? slots : smaller)
    assert.deepEqual(tx.witnesses.map(w => (w.length - 2) / 2), r.witness_bytes)
    for (const [group, file] of r.policies.entries()) {
      const index = saved.files.indexOf(file)
      assert.ok(index >= saved.files.length / 2)
      const entry = r.recipe.actions[group ? 'second' : 'first'].entry
      assert.equal(entry.script.code_hash, saved.code_hashes[index])
      codes.add(entry.script.code_hash)
      const table = Buffer.from(tx.witnesses[group].slice(2), 'hex')
      assert.equal(table.readUInt32LE(), table.length)
      const inputType = table.readUInt32LE(8)
      const outputType = table.readUInt32LE(12)
      assert.equal(table.readUInt32LE(inputType), 5)
      assert.equal(outputType, inputType + 9)
      assert.equal(table.length, outputType + 4)
      assert.equal(table.readUInt32LE(outputType), 0)
      if (option === '--records-only') continue
      const dir = `${base}/${basename(file, '.elf')}-build`
      const meta = json(`${dir}/metadata.json`)
      assert.equal(meta.runtime.proof_plan.length, 34)
      assert.equal(meta.locks[0].effects.context_reads.length, 4)
      assert.deepEqual(meta.locks[0].effects.process_ops, ['exec'])
      for (const mode of ['developer', 'architect']) {
        const sdk = await import(`../../${dir}/${mode}-sdk/src/index.ts`)
        assert.deepEqual(sdk.entryWitnessContracts.entries, [{kind:'lock', name:'unlock', params:[]}])
        assert.equal(sdk.encodeLockEntryWitness('unlock', []).length, 0)
        assert.throws(() => sdk.encodeLockEntryWitness('unlock', [1]))
        const checked = json(`${base}/${stage}-${mode}.json`)
        const {inputs, witnesses} = checked.transaction
        assert.equal(checked.artifacts.length, groups)
        assert.deepEqual(checked.artifacts[group].deployment.script, inputs[group].lock)
        assert.deepEqual(witnesses.map(w => w.raw.bytes), tx.witnesses)
        if (groups === 2) {
          assert.deepEqual(inputs[0].lock, inputs[2].lock)
          assert.notDeepEqual(inputs[0].lock, inputs[1].lock)
          assert.equal(checked.roles[2].artifact, checked.roles[0].artifact)
        }
      }
    }
  }
}
assert.equal(codes.size, 1)
console.log(option ? 'Signed records agree.' : 'Both SDKs preserved every slot, group and external program binding.')
