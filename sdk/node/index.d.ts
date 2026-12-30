import type { ChildProcessWithoutNullStreams } from 'node:child_process'

export interface SessionOptions {
  /** Complete parent map before package actions. Defaults to an empty map. */
  parent?: Readonly<Record<string, string | undefined>>
  target?: { platform: string, arch: string }
  /** Trust linked family/version directories in development repositories. */
  followLinks?: boolean
}

export interface PackageCompletion {
  name: string
  versions: string[]
  description: string | null
}

export interface ResolvedPackage {
  name: string
  version: string | null
  root: string | null
  tools: string[]
  /** Extensible package metadata, including optional_requires and provides. */
  metadata: Record<string, unknown>
}

export interface Resolution {
  packages: ResolvedPackage[]
  environment: Record<string, string>
}

export interface EnvironmentPlan {
  schema_version: number
  packages: ResolvedPackage[]
  environment_keys: string[]
}

export interface VariantHandle {
  name: string
  version?: string | null
  index?: number | null
  attributes?: Readonly<Record<string, string>>
}

export interface PackageCacheEvent {
  operation: 'lookup' | 'add' | 'remove' | 'clean'
  handle: VariantHandle | null
  status: number | null
  statusName: string | null
  path: string | null
  sourceRoot: string | null
  force: boolean
  entriesDeleted: number
  bytesDeleted: number
}

export interface PackageCacheResult {
  status: number
  statusName: string
  path: string | null
}

export interface PackageCacheOptions {
  readOnly?: boolean
}

export class Session {
  constructor(repositories: readonly string[], options?: SessionOptions)
  /** Drop cached family lookups. Pending queries keep the previous session. */
  refresh(): void
  skippedFamilies(): string[]
  packages(prefix?: string, limit?: number): Promise<PackageCompletion[]>
  versions(name: string, prefix?: string, limit?: number): Promise<string[]>
  complete(prefix: string, limit?: number): Promise<string[]>
  resolve(requests: readonly string[]): Promise<Resolution>
  /** Resolve strictly into a redacted plan without plaintext environment values. */
  resolvePlan(requests: readonly string[]): Promise<EnvironmentPlan>
}

export class PackageCache {
  constructor(path: string, options?: PackageCacheOptions)
  addHook(callback: (event: PackageCacheEvent) => void): number
  removeHook(id: number): boolean
  clearHooks(): void
  getCachedRoot(handle: VariantHandle): PackageCacheResult
  addVariant(handle: VariantHandle, sourceRoot: string, force?: boolean): PackageCacheResult
  removeVariant(handle: VariantHandle): PackageCacheResult
  clean(timeLimitSecs?: number): { entriesDeleted: number, bytesDeleted: number }
}

/** Spawn directly with the resolved environment. Arguments are literal. */
export function spawnResolved(
  resolution: Resolution,
  program: string,
  args?: readonly string[],
  options?: { cwd?: string, signal?: AbortSignal }
): ChildProcessWithoutNullStreams
