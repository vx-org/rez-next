'use strict'

const assert = require('node:assert/strict')
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const { once } = require('node:events')
const { PackageCache, Session, spawnResolved } = require('@vx-org/rez-next')

async function main() {
  const repo = path.resolve('packages')
  const secondaryRepo = path.resolve('packages-secondary')
  const parent = { SDK_INPUT: 'kept' }
  const session = new Session([repo, secondaryRepo], { parent })
  parent.SDK_INPUT = 'changed'
  const [families, versions, candidates] = await Promise.all([
    session.packages('sdk_py'),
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
  assert.deepEqual(app.metadata.optional_requires, ['sdk_optional_tool-1'])
  assert.equal(app.metadata.studio_channel, 'stable')
  assert.equal(app.metadata.studio_priority, 42)
  assert.equal(app.metadata.studio_enabled, true)
  assert.deepEqual(app.metadata.studio_tags, ['dcc', 'agent'])
  assert.deepEqual(app.metadata.studio_limits, { max_workers: 4 })
  assert.equal(resolved.packages.some(pkg => pkg.name === 'sdk_optional_tool'), false)

  const plan = await session.resolvePlan(['sdk_app', 'sdk_python<3.10'])
  assert.equal(plan.schema_version, 1)
  assert.deepEqual(plan.packages, resolved.packages)
  assert.deepEqual(plan.environment_keys, Object.keys(resolved.environment).sort())
  assert.equal(JSON.stringify(plan).includes('must not leak'), false)
  assert.equal(JSON.stringify(plan).includes('"kept"'), false)
  assert.equal('environment' in plan, false)
  await assert.rejects(session.resolve(['sdk_python>=3.11', 'sdk_python<3.10']), /conflict|version|resolve/i)

  const virtual = await session.resolve(['sdk_virtual'])
  assert.equal(virtual.packages.length, 1)
  assert.equal(virtual.packages[0].name, 'sdk_provider')
  assert.deepEqual(virtual.packages[0].metadata.provides, ['sdk_virtual'])
  assert.equal(virtual.environment.REZ_SDK_PROVIDER_VERSION, '1.0')
  const secondary = await session.resolve(['sdk_secondary'])
  assert.equal(secondary.packages[0].name, 'sdk_secondary')

  const profileB = await session.resolve(['sdk_app', 'sdk_python>=3.11'])
  assert.equal(profileB.environment.REZ_SDK_PYTHON_VERSION, '3.11.0')
  const planB = await session.resolvePlan(['sdk_app', 'sdk_python>=3.11'])
  assert.equal(planB.schema_version, 1)
  assert.deepEqual(planB.packages, profileB.packages)

  const literal = 'two words & $(literal) "quoted"'
  for (const [envResult, expectedPy] of [[resolved, '3.9.0'], [profileB, '3.11.0']]) {
    const child = spawnResolved(envResult, process.execPath, [
      '-e',
      'console.log(JSON.stringify([process.env.SDK_INPUT, process.env.REZ_SDK_PYTHON_VERSION, process.env.SDK_HOST_ONLY ?? null, process.argv[1]]))',
      literal
    ])
    let stdout = ''
    child.stdout.setEncoding('utf8').on('data', data => { stdout += data })
    const [status] = await once(child, 'close')
    assert.equal(status, 0)
    assert.deepEqual(JSON.parse(stdout), ['kept', expectedPy, null, literal])
  }
  assert.equal(process.env.SDK_HOST_ONLY, 'must not leak')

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
    assert.deepEqual(await session.complete('sdk_'), [
      'sdk_app', 'sdk_provider', 'sdk_python', 'sdk_secondary'
    ])
    assert.deepEqual(session.skippedFamilies(), [path.basename(family)])
    await assert.rejects(session.versions(path.basename(family)), /syntax error/i)
  } finally {
    fs.unlinkSync(path.join(broken, 'package.py'))
    fs.rmdirSync(broken)
    fs.rmdirSync(family)
  }

  const cacheRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'rez-next-node-cache-'))
  const sourceRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'rez-next-node-source-'))
  const benchmarkRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'rez-next-node-benchmark-'))
  const benchmarkHookRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'rez-next-node-benchmark-hook-'))
  try {
    fs.writeFileSync(path.join(sourceRoot, 'payload.txt'), 'payload')
    const cache = new PackageCache(cacheRoot)
    const cacheEvents = []
    const hookId = cache.addHook(event => cacheEvents.push(event))
    const handle = { name: 'sdk_python', version: '3.11.0', index: null }
    assert.equal(cache.getCachedRoot(handle).statusName, 'not_found')
    assert.equal(cache.addVariant(handle, sourceRoot, true).statusName, 'created')
    assert.equal(cache.removeVariant(handle).statusName, 'removed')
    assert.equal(cache.clean().entriesDeleted, 1)
    assert.deepEqual(
      new Set(cacheEvents.map(event => event.operation)),
      new Set(['lookup', 'add', 'remove', 'clean'])
    )
    assert.equal(cacheEvents.find(event => event.operation === 'add').statusName, 'created')
    const eventCount = cacheEvents.length
    const failingHookId = cache.addHook(() => { throw new Error('observer failure') })
    cache.getCachedRoot(handle)
    assert.equal(cache.removeHook(failingHookId), true)
    assert.equal(cache.removeHook(hookId), true)
    cache.getCachedRoot(handle)
    assert.equal(cacheEvents.length, eventCount + 1)

    const benchmark = (cacheToMeasure, count = 1000) => {
      for (let i = 0; i < 50; i++) cacheToMeasure.getCachedRoot(handle)
      const samples = []
      for (let round = 0; round < 5; round++) {
        const start = process.hrtime.bigint()
        for (let i = 0; i < count; i++) cacheToMeasure.getCachedRoot(handle)
        samples.push(Number(process.hrtime.bigint() - start) / count / 1000)
      }
      samples.sort((a, b) => a - b)
      return samples[Math.floor(samples.length / 2)]
    }
    const benchmarkCache = new PackageCache(benchmarkRoot)
    benchmarkCache.addVariant(handle, sourceRoot, true)
    const benchmarkHookCache = new PackageCache(benchmarkHookRoot)
    benchmarkHookCache.addVariant(handle, sourceRoot, true)
    benchmarkHookCache.addHook(() => {})
    console.log(`Node package-cache lookup median ${benchmark(benchmarkCache).toFixed(2)} us`)
    console.log(`Node package-cache lookup with hook median ${benchmark(benchmarkHookCache).toFixed(2)} us`)
  } finally {
    fs.rmSync(cacheRoot, { recursive: true, force: true })
    fs.rmSync(sourceRoot, { recursive: true, force: true })
    fs.rmSync(benchmarkRoot, { recursive: true, force: true })
    fs.rmSync(benchmarkHookRoot, { recursive: true, force: true })
  }
  console.log('Node SDK consumer passed')
}

process.env.SDK_HOST_ONLY = 'must not leak'
main().catch(error => {
  console.error(error)
  process.exitCode = 1
})
