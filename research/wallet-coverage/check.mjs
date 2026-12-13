// SPDX-License-Identifier: MIT
import { strict as assert } from 'node:assert'
import { readFileSync, readdirSync } from 'node:fs'
import { pathToFileURL } from 'node:url'
import { resolve as path } from 'node:path'
import { bytes, pack, resolve } from './wire.mjs'

const { reviewResolvedLockMessage: review } = await import(pathToFileURL(path(process.argv[2],'src/index.ts')))
const dir = '../resolved-group/repeat/'
const studies = readdirSync(dir).filter(f => /^signed.*\.json$/.test(f)).map(f => JSON.parse(readFileSync(dir+f)))
const rows = readFileSync(dir+'coverage.jsonl','utf8').trim().split('\n').map(JSON.parse)
const cases = new Map()
for (const study of studies) {
  for (const arm of ['original','cellscript']) {
    for (const item of study[arm]) {
      assert.equal(item.status.status,'committed')
      cases.set(item.tx_hash,{tx:item.tx,previous:[study.deployment,...study[arm]],translated:arm === 'cellscript'})
    }
  }
}
assert.equal(cases.size,studies.length*4)
assert.equal(rows.length,studies.length*6)
const covered = new Set()
for (const row of rows) {
  const {tx, previous, translated} = cases.get(row.transaction)
  assert.equal(translated, row.translated)
  const packed = pack(tx)
  const cells = resolve(tx,previous)
  const owner = bytes(row.lock)
  const domain = Buffer.alloc(16)
  assert.equal(domain.write(row.domain),row.domain.length)
  const profile = {kind:'resolved-group',personalization:[...domain]}
  const result = review(packed,cells,owner,profile)
  assert.equal('0x'+Buffer.from(result.digest).toString('hex'),row.digest)
  assert.equal(result.descriptor,row.descriptor)
  assert.equal(result.packed_hash,row.packed)
  assert.deepEqual(result.coverage.group_inputs,row.group)
  assert.deepEqual(result.coverage.omitted_slots,row.omitted)
  assert.equal(result.coverage.updates.length,row.updates)
  const head = bytes(tx.witnesses[row.group[0]])
  assert.equal(head.readUInt32LE(16),row.head_lock_bytes)
  const edited = structuredClone(tx)
  head[20] ^= 1
  edited.witnesses[row.group[0]] = '0x'+head.toString('hex')
  const other = review(pack(edited),cells,owner,profile)
  assert.notEqual(result.packed_hash,other.packed_hash)
  assert.equal(result.descriptor,other.descriptor)
  assert.deepEqual(result.digest,other.digest)
  const stale = structuredClone(cells)
  stale[0].data = Buffer.concat([stale[0].data, Buffer.of(0)])
  assert.notDeepEqual(review(packed,stale,owner,profile).digest,result.digest)
  stale[0].out_point[0] ^= 1
  assert.throws(() => review(packed,stale,owner,profile))
  covered.add(row.transaction)
}
assert.equal(covered.size,cases.size)
console.log(rows.length,'signed Lock profiles from',cases.size,'transactions verified with three changes per profile.')
