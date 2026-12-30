'use strict'

const { spawn } = require('node:child_process')
const { resolve } = require('node:path')
const { NativePackageCache, NativeSession } = require('./rez_next.node')

function strings(values, name) {
  if (!Array.isArray(values) || values.some(item =>
    typeof item !== 'string' || !item.trim() || item.includes('\0')
  )) {
    throw new TypeError(name + ' must be an array of non-empty strings')
  }
  return values
}

function checkedLimit(value) {
  if (!Number.isInteger(value) || value < 0 || value > 0xffffffff) {
    throw new RangeError('limit must be a non-negative 32-bit integer')
  }
  return value
}

class Session {
  #settings
  #native

  constructor(repositories, { parent = {}, target, followLinks = false } = {}) {
    const paths = strings(repositories, 'repositories').map(path => resolve(path))
    if (parent === null || typeof parent !== 'object' || Array.isArray(parent)) {
      throw new TypeError('parent must be an environment object')
    }
    const entries = Object.entries(parent).filter(([, value]) => value !== undefined)
    for (const [key, value] of entries) {
      if (!key || /[=\0]/.test(key) || typeof value !== 'string' || value.includes('\0')) {
        throw new TypeError('invalid parent environment entry for ' + key)
      }
    }
    if (target !== undefined && (!target?.platform || !target?.arch)) {
      throw new TypeError('target requires platform and arch')
    }
    if (typeof followLinks !== 'boolean') {
      throw new TypeError('followLinks must be a boolean')
    }
    this.#settings = [paths, Object.fromEntries(entries), followLinks, target?.platform, target?.arch]
    this.refresh()
  }

  refresh() {
    this.#native = new NativeSession(...this.#settings)
  }

  skippedFamilies() {
    return this.#native.skippedFamilies()
  }

  async packages(prefix = '', limit = 100) {
    return this.#native.packages(prefix, checkedLimit(limit))
  }

  async versions(name, prefix = '', limit = 100) {
    return this.#native.versions(name, prefix, checkedLimit(limit))
  }

  async complete(prefix, limit = 100) {
    return this.#native.complete(prefix, checkedLimit(limit))
  }

  async resolve(requests) {
    return this.#native.resolve(strings(requests, 'requests'))
  }

  async resolvePlan(requests) {
    return this.#native.resolvePlan(strings(requests, 'requests'))
  }
}

const CACHE_STATUS_NAMES = [
  'not_found', 'found', 'created', 'copying',
  'copy_stalled', 'pending', 'removed', 'skipped'
]
const CACHE_STATUS_CODES = Object.fromEntries(CACHE_STATUS_NAMES.map((name, code) => [name, code]))

function cacheHandle(value) {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) {
    throw new TypeError('handle must be an object')
  }
  if (typeof value.name !== 'string' || !value.name || value.name.includes('\0')) {
    throw new TypeError('handle.name must be a non-empty string')
  }
  if (value.version !== undefined && value.version !== null &&
      (typeof value.version !== 'string' || value.version.includes('\0'))) {
    throw new TypeError('handle.version must be a string or null')
  }
  if (value.index !== undefined && value.index !== null &&
      (!Number.isInteger(value.index) || value.index < 0)) {
    throw new TypeError('handle.index must be a non-negative integer or null')
  }
  if (value.attributes !== undefined &&
      (value.attributes === null || typeof value.attributes !== 'object' || Array.isArray(value.attributes))) {
    throw new TypeError('handle.attributes must be an object')
  }
  return {
    name: value.name,
    version: value.version ?? null,
    index: value.index ?? null,
    attributes: value.attributes ?? {}
  }
}

function normalizeCacheEvent(event) {
  const rawStatus = event.status ?? null
  const status = typeof rawStatus === 'number'
    ? rawStatus
    : rawStatus === null ? null : CACHE_STATUS_CODES[rawStatus] ?? null
  return {
    operation: event.operation,
    handle: event.handle ?? null,
    status,
    statusName: status === null ? null : CACHE_STATUS_NAMES[status] ?? null,
    path: event.path ?? null,
    sourceRoot: event.source_root ?? null,
    force: Boolean(event.force),
    entriesDeleted: Number(event.entries_deleted ?? 0),
    bytesDeleted: Number(event.bytes_deleted ?? 0)
  }
}

class PackageCache {
  #native
  #hooks = new Map()
  #nextHook = 1

  constructor(path, { readOnly = false } = {}) {
    if (typeof path !== 'string' || !path.trim() || path.includes('\0')) {
      throw new TypeError('path must be a non-empty string')
    }
    if (typeof readOnly !== 'boolean') {
      throw new TypeError('readOnly must be a boolean')
    }
    this.#native = new NativePackageCache(resolve(path), readOnly)
  }

  addHook(callback) {
    if (typeof callback !== 'function') throw new TypeError('callback must be a function')
    const id = this.#nextHook++
    this.#hooks.set(id, callback)
    return id
  }

  removeHook(id) {
    return this.#hooks.delete(id)
  }

  clearHooks() {
    this.#hooks.clear()
  }

  #dispatch() {
    const events = this.#native.pollEvents()
    for (const event of events) {
      const normalized = normalizeCacheEvent(event)
      for (const callback of this.#hooks.values()) {
        try {
          callback(normalized)
        } catch (_) {
          // Hooks observe cache operations and cannot change their results.
        }
      }
    }
  }

  #invoke(method, ...args) {
    try {
      return this.#native[method](...args)
    } finally {
      this.#dispatch()
    }
  }

  getCachedRoot(handle) {
    return this.#invoke('getCachedRoot', cacheHandle(handle))
  }

  addVariant(handle, sourceRoot, force = false) {
    if (typeof sourceRoot !== 'string' || !sourceRoot.trim() || sourceRoot.includes('\0')) {
      throw new TypeError('sourceRoot must be a non-empty string')
    }
    if (typeof force !== 'boolean') throw new TypeError('force must be a boolean')
    return this.#invoke('addVariant', cacheHandle(handle), resolve(sourceRoot), force)
  }

  removeVariant(handle) {
    return this.#invoke('removeVariant', cacheHandle(handle))
  }

  clean(timeLimitSecs) {
    if (timeLimitSecs !== undefined &&
        (!Number.isInteger(timeLimitSecs) || timeLimitSecs < 0)) {
      throw new RangeError('timeLimitSecs must be a non-negative integer')
    }
    return this.#invoke('clean', timeLimitSecs)
  }
}

function spawnResolved(resolution, program, args = [], options = {}) {
  const env = { ...resolution.environment }
  if (process.platform === 'win32') {
    for (const name of ['SystemRoot', 'WINDIR']) {
      if (process.env[name] && !Object.keys(env).some(key => key.toUpperCase() === name.toUpperCase())) {
        env[name] = process.env[name]
      }
    }
  }
  return spawn(program, args, {
    cwd: options.cwd,
    signal: options.signal,
    windowsHide: true,
    shell: false,
    env
  })
}

exports.Session = Session
exports.PackageCache = PackageCache
exports.spawnResolved = spawnResolved
