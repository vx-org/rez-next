# rez-next for Node.js

Use the tarball for your OS and CPU with Node.js 18 or newer. The native
Node-API module is included. No Rez installation, Python interpreter or
runtime compilation is required.

Install a local artifact with `npm install ./vx-org-rez-next-0.1.0-win32-x64.tgz`
or the corresponding host filename.

```js
const { Session, spawnResolved } = require('@vx-org/rez-next')

async function run(repo, program) {
  const session = new Session([repo], { parent: { PATH: process.env.PATH ?? '' } })
  const matches = await session.complete('~python-3.', 20)
  console.log(matches)
  const context = await session.resolve(['python-3'])
  const child = spawnResolved(context, program, ['--version'])
  child.stdout.pipe(process.stdout)
  child.stderr.pipe(process.stderr)
  child.on('error', console.error)
}
```

`packages(prefix, limit)` returns grouped metadata. `versions(name, prefix, limit)`
returns unique versions in Rez order. `complete(prefix, limit)` preserves
request operators. All three default to at most 100 results. `resolve(requests)`
returns a complete environment and selected package roots, tools and extensible
`metadata`. Built-in keys include `optional_requires` and `provides`, while
custom JSON-compatible package attributes keep their value types. Await all
four methods and handle rejections. An unknown family yields empty completions
and rejects a required resolution.

Paths are fixed at construction. A session caches the first lookup of each
family, including failures. Call `session.refresh()` after installs or edits.
Queries already in progress finish on the prior session. Use
`{ target: { platform: 'windows', arch: 'AMD64' } }` when the bundle includes
exact platform and architecture packages.

When family or version directories link to trusted source checkouts, opt in
with `{ followLinks: true }`. The default skips linked directories. Packages
with unsupported Python activation hooks may still appear in completions.
An attempt to activate such a package rejects the promise.

Use `session.skippedFamilies()` after a prefix query to report unreadable
families. An exact `versions(name)` query rejects with the underlying error.
`refresh()` clears the list.

The default parent is empty. Supply a complete parent map explicitly when
needed. Only activate trusted repositories and avoid logging environment values.
`spawnResolved` launches a direct child with piped standard streams. Supply a
trusted absolute program path when executable discovery must be deterministic.
Windows receives required system variables when missing. The parent process
environment is unchanged.

## Payload package-cache hooks

`PackageCache` uses the same event fields as the Rust and Python cache APIs.
Callbacks receive `lookup`, `add`, `remove`, or `clean` events with the variant
handle, status, paths, force flag and cleanup counters.

```js
const { PackageCache } = require('@vx-org/rez-next')

const cache = new PackageCache('/var/tmp/rez-cache')
const hookId = cache.addHook(event => {
  console.log(event.operation, event.statusName)
})
const handle = { name: 'python', version: '3.12.0', index: null }
cache.getCachedRoot(handle)
cache.removeHook(hookId)
```

Hook exceptions are isolated from cache results. `addHook` returns a numeric id
that can be removed with `removeHook`, and `clearHooks` removes all callbacks.
The native layer keeps the event schema in Rust and the JavaScript wrapper
dispatches callbacks synchronously after each cache operation.
