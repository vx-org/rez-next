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

export class Session {
  constructor(repositories: readonly string[], options?: SessionOptions)
  /** Drop cached family lookups. Pending queries keep the previous session. */
  refresh(): void
  skippedFamilies(): string[]
  packages(prefix?: string, limit?: number): Promise<PackageCompletion[]>
  versions(name: string, prefix?: string, limit?: number): Promise<string[]>
  complete(prefix: string, limit?: number): Promise<string[]>
  resolve(requests: readonly string[]): Promise<Resolution>
}

/** Spawn directly with the resolved environment. Arguments are literal. */
export function spawnResolved(
  resolution: Resolution,
  program: string,
  args?: readonly string[],
  options?: { cwd?: string, signal?: AbortSignal }
): ChildProcessWithoutNullStreams
