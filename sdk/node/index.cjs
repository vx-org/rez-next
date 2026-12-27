'use strict'

const { spawn } = require('node:child_process')
const { resolve } = require('node:path')
const { NativeSession } = require('./rez_next.node')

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
exports.spawnResolved = spawnResolved
