// SPDX-License-Identifier: MIT
import { strict as assert } from 'node:assert'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { bytes, pack, resolve } from './wire.mjs'

const dir = process.env.RUN_DIR
const hex = b => Buffer.from(b).toString('hex')
const read = file => JSON.parse(readFileSync(file))
const expected = process.argv[2] === '--fresh'
  ? createHash('sha256').update(readFileSync(process.env.CKB_BIN)).digest('hex')
  : '4920513cd602d55393c860a20502a1b20b472a8d5b81d06f63579933585c21bb'
const cases = readdirSync(dir).filter(x => /^signed.*\.json$/.test(x))
assert.deepEqual(cases.sort(), readdirSync('research/deployed-review/receipts').filter(x => /^signed.*\.json$/.test(x)).sort())
let audits = 0
for (const file of cases) {
  const report = read(join(dir,file))
  assert.equal(report.binary_sha256,'0x'+expected)
  assert.equal(report.revision,readFileSync('node/ckb.rev','utf8').trim())
  assert.equal(report.cellscript.length,2)
  for (const [step,item] of report.cellscript.entries()) {
    const work = join(dir,'replay',file,String(step))
    const rows = read(join(work,'sessions.json'))
    const groups = step === 0 ? [[0,2],[1]] : [[0]]
    assert.equal(rows.length,groups.length*2)
    const tx = item.tx
    const packed = pack(tx)
    const inputs = resolve(tx,[report.deployment, ...report.cellscript.slice(0,step)])
    const seen = new Set()
    const sessions = new Set()
    for (const row of rows) {
      const {request,policy,mode} = row
      const head = request.writer
      assert.equal(row.transaction,item.tx_hash)
      assert.equal(row.step,step)
      assert.ok(['developer','architect'].includes(mode))
      assert.equal(policy.seal.slot,head)
      assert.equal(policy.seal.minimum,bytes(tx.witnesses[head]).readUInt32LE(16))
      assert.equal(policy.seal.maximum,policy.seal.minimum)
      assert.deepEqual(request.predecessors,[])
      assert.equal(request.transcript.kind,'lock')
      const scope = request.transcript.value
      assert.deepEqual(scope.group_inputs,groups[head])
      assert.equal(scope.profile.kind,'resolved-group')
      const sdk = join(work,row.package+'-build',mode+'-sdk')
      const manifest = read(join(sdk,'cellscript-builder-manifest.json'))
      assert.equal(manifest.interface_hash,hex(policy.interface))
      assert.equal(manifest.artifact_hash,hex(policy.executable))
      const {reviewResolvedLockMessage: review} = await import(pathToFileURL(join(sdk,'src/index.ts')))
      const owner = Buffer.from(policy.policy)
      const audit = review(packed,inputs,owner,scope.profile)
      assert.deepEqual(audit.coverage,scope)
      assert.equal(audit.descriptor,request.descriptor)
      assert.deepEqual([...audit.digest],request.message.digest)
      assert.equal('0x'+hex(audit.digest),item.messages[head])
      const edited = structuredClone(tx)
      const sig = bytes(edited.witnesses[head])
      sig[20] ^= 1
      edited.witnesses[head] = '0x'+hex(sig)
      const other = review(pack(edited),inputs,owner,scope.profile)
      assert.notEqual(audit.packed_hash,other.packed_hash)
      assert.deepEqual(other.digest,audit.digest)
      edited.witnesses[tx.inputs.length] += '00'
      assert.notDeepEqual(review(pack(edited),inputs,owner,scope.profile).digest,audit.digest)
      const stale = structuredClone(inputs)
      stale[0].out_point[0] ^= 1
      assert.throws(() => review(packed,stale,owner,scope.profile))
      sessions.add(request.session)
      seen.add(mode+'-'+head)
      audits++
    }
    assert.equal(sessions.size,2)
    assert.equal(seen.size,rows.length)
  }
}
assert.equal(audits,6*cases.length)
console.log(audits,'independent SDK reviews of signed Lock requests passed')
