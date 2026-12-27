# Runtime and build measurements

These local measurements compare the SDK changes with rez-next commit
`58d78a92` on 26 December 2026. They use Rust 1.99.0, local files and
synthetic package definitions. The baseline is the previous Rust code.
Upstream Python Rez is used for behavioural tests separately.

## Resolving a small dependency graph

Each request brings in one transitive dependency and sets an environment
variable. The benchmark checks both outcomes on every iteration. It creates
the temporary directory tree before starting the timer. The session column
reuses parsed definitions and constructs a new environment on every call. The
benchmark also prints `snapshot=true` rows for the SDK-owned snapshot and
metadata serialization path.

| Unrelated families | Baseline | Fresh resolve | Reused session |
| ---: | ---: | ---: | ---: |
| 0 | 1.076 ms | 0.474 ms | 0.019 ms |
| 500 | 78.781 ms | 0.362 ms | 0.019 ms |
| 1,500 | 349.109 ms | 0.613 ms | 0.021 ms |

These are medians of three run medians on Windows x64 with MSVC. The order
of the binaries alternated. Each run excluded one warm-up, then timed 101
resolves at size zero and 31 at the larger sizes. The profiling build of the
new runtime disabled the CLI feature. A fresh resolve reads just the requested
families. The per-session cache trades memory for fewer reads. Call `refresh()`
after repository changes.

```sh
vx cargo build --locked -p rez-next-runtime --no-default-features --example resolve_benchmark --profile profiling
target/profiling/examples/resolve_benchmark 1500 31
```

Use the target directory reported by Cargo if one is configured. To reproduce
the baseline with the same fixture, copy the example into the older checkout
and retain its `runtime.resolve` branch only. That checkout predates sessions
and the optional CLI feature.

## Building package variants

The [variant benchmark](../benchmarks/build_variants.py) ran eight variants
against separate compiler versions. Each custom build had to produce its own
marker file. CLI startup, solving, environment generation and process startup
are included. Input generation and marker validation are outside the timer.

On Linux x64 the median of 15 runs after one warm-up was **547.26 ms** for
the baseline and **70.22 ms** for the new build, about **87% less elapsed
time**. Both used the development profile. A single runtime and repository
cache serve the batch. Each variant still gets a fresh solver and environment.
The text-mode build loop waits for events and task completion. This small
fixture emphasizes orchestration overhead. Builds dominated by external
compilation will see a different percentage.

```sh
vx python benchmarks/build_variants.py /path/to/baseline /path/to/current --variants 8 --samples 15
```

## Compiling the Rust runtime

The Linux x64 test used a Debian 12 container with six CPUs and five Cargo
jobs. Each build started with an empty target directory and a populated local
registry. Three rounds rotated the order of the configurations. The size
column measures the whole development target directory with `du -sk`.

| Library build | Wall time | CPU time | Target size | Cargo compilation units |
| --- | ---: | ---: | ---: | ---: |
| Baseline | 22.73 s | 104.25 s | 1,060,880 KiB | 175 |
| Current defaults | 18.91 s | 84.76 s | 790,100 KiB | 174 |
| Current library only | 18.63 s | 80.89 s | 772,892 KiB | 162 |

These are medians. Wall time varied with host load. An earlier trial that
overlapped other builds ranged from 21 to 77 seconds, so avoid running
unrelated builds during comparison. The development profile retains debugging
information for workspace crates and omits third-party debug symbols.
Production optimization settings are unchanged.

```sh
vx cargo build --offline --locked -j 5 -p rez-next-runtime --lib --target-dir target/measure-default
vx cargo build --offline --locked -j 5 -p rez-next-runtime --lib --no-default-features --target-dir target/measure-embedded
```

Use a new target directory for each run. The library-only setting omits Clap
in consumers that do not otherwise require the CLI.

## Compatibility feature baseline

The Runtime API contract also includes three repository scenarios that stay in
the regular SDK test lane.

| Scenario | Expected result |
| --- | --- |
| Two repository paths | Both families resolve, with earlier paths retaining priority |
| Missing `optional_requires` entry | Strict resolution succeeds |
| `provides` virtual family | The real package payload is selected and exported |

The same scenarios run through the Python Runtime session, Node.js consumer,
and C++17 consumer. They remain separate from the timing table so performance
comparisons continue to measure the same graph.

## Package-cache hook baseline

The SDK consumer check also measures 5 rounds of 1,000 warm
`getCachedRoot`/`get_cached_root` calls after one seed variant and 50 warm-up
calls. The event queue is drained after every operation. One Windows x64/MSVC
debug run produced the following values.

| SDK | Lookup median | Lookup with an empty hook median |
| --- | ---: | ---: |
| Node.js 22 | 400.90 µs | 402.67 µs |
| C++17 | 412.14 µs | 407.59 µs |

Filesystem timestamp updates dominate this small payload fixture. The single
run shows normal host noise, so the numbers are a reference for regression
tracking and do not establish a performance improvement from callback
registration. Re-run the consumer check on the same machine and build profile
when comparing changes.

```sh
vx uv run --no-project python scripts/package_sdks.py --debug --check
```
