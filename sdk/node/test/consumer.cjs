'use strict'

const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const { once } = require('node:events')
const { Session, spawnResolved } = require('@vx-org/rez-next')

async function main() {
  const repo = path.resolve('packages')
  const parent = { SDK_INPUT: 'kept' }
  const session = new Session([repo], { parent })
  parent.SDK_INPUT = 'changed'
  const [families, versions, candidates] = await Promise.all([
    session.packages('sdk_p'),
    session.versions('sdk_python', '3.'),
    session.complete('~sdk_python-3', 1)
  ])
  assert.deepEqual(versions, ['3.11.0', '3.9.0'])
  assert.deepEqual(families, [{ name: 'sdk_python', versions, description: 'Studio interpreter' }])
  assert.deepEqual(candidates, ['~sdk_python-3.11.0'])
  assert.deepEqual(await session.complete('!sdk_python>=3.9'), ['!sdk_python>=3.9.0'])
  assert.deepEqual(await session.packages('', 0), [])
  assert.deepEqual(session.skippedFamilies(), [])
  await assert.rejects(session.versions('sdk_python', '', -1), RangeError)
  await assert.rejects(session.versions('../other'), /Invalid/)
  await assert.rejects(session.resolve(['sdk_missing']), /missing/)
  assert.throws(() => new Session([]), /at least one/)
  assert.throws(() => new Session([repo], { target: { platform: 'windows' } }), /arch/)
  assert.throws(() => new Session([repo], { followLinks: 'true' }), /boolean/)

  const resolved = await session.resolve(['sdk_app', 'sdk_python<3.10'])
  assert.equal(resolved.environment.REZ_SDK_PYTHON_VERSION, '3.9.0')
  assert.equal(resolved.environment.SDK_INPUT, 'kept')
  assert.equal(resolved.environment.SDK_ROOT, path.join(repo, 'sdk_app', '1.0'))
  assert.equal(resolved.environment.SDK_HOST_ONLY, undefined)
  assert.equal(resolved.packages.length, 2)
  const app = resolved.packages.find(pkg => pkg.name === 'sdk_app')
  assert.equal(app.root, resolved.environment.SDK_ROOT)
  assert.deepEqual(app.tools, ['sdk_tool'])
  const literal = 'two words & $(literal) "quoted"'
  const child = spawnResolved(resolved, process.execPath, [
    '-e', 'console.log(JSON.stringify([process.env.SDK_INPUT, process.argv[1]]))', literal
  ])
  let stdout = ''
  child.stdout.setEncoding('utf8').on('data', data => { stdout += data })
  const [status] = await once(child, 'close')
  assert.equal(status, 0)
  assert.deepEqual(JSON.parse(stdout), ['kept', literal])

  const marker = path.join(repo, 'sdk_python', '.ignore3.11.0')
  fs.writeFileSync(marker, '')
  try {
    const pending = session.versions('sdk_python')
    session.refresh()
    assert.deepEqual(await pending, versions)
    assert.deepEqual(await session.versions('sdk_python'), ['3.9.0'])
  } finally {
    fs.unlinkSync(marker)
  }
  const family = fs.mkdtempSync(path.join(repo, 'sdk_unreadable_'))
  const broken = path.join(family, '1')
  fs.mkdirSync(broken)
  fs.writeFileSync(path.join(broken, 'package.py'), 'name = [')
  try {
    session.refresh()
    assert.deepEqual(await session.complete('sdk_'), ['sdk_app', 'sdk_python'])
    assert.deepEqual(session.skippedFamilies(), [path.basename(family)])
    await assert.rejects(session.versions(path.basename(family)), /syntax error/i)
  } finally {
    fs.unlinkSync(path.join(broken, 'package.py'))
    fs.rmdirSync(broken)
    fs.rmdirSync(family)
  }
  console.log('Node SDK consumer passed')
}

process.env.SDK_HOST_ONLY = 'must not leak'
main().catch(error => {
  console.error(error)
  process.exitCode = 1
})
