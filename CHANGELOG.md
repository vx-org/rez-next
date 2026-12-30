# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.7](https://github.com/vx-org/rez-next/compare/v0.4.6...v0.4.7) (2026-12-30)


### 🚀 Features

* **cache:** add extensible package-cache hooks ([f97d4e4](https://github.com/vx-org/rez-next/commit/f97d4e4535d342b3a64c0afd0f23e2b12022d88d))
* **cmake:** add Maya plugin build example ([28148bf](https://github.com/vx-org/rez-next/commit/28148bf315aa19ec3708f470bf18759b6ffd6096))
* **sdk:** add redacted EnvironmentPlan and cross-SDK parity tests ([93ec522](https://github.com/vx-org/rez-next/commit/93ec522edc5708073303a60f64a99f21eccfae49))
* **sdk:** add redacted EnvironmentPlan and cross-SDK parity tests ([225a1e9](https://github.com/vx-org/rez-next/commit/225a1e945321d3067ac0b8749d34e04b12c027aa))
* **sdk:** expose package-cache hooks in Node and C++ ([018c967](https://github.com/vx-org/rez-next/commit/018c9673d09de2bafddae5d031b71f854bc98952))


### 🐛 Bug Fixes

* **sdk:** add runtime.pyi stubs, avoid env cloning in redacted_plan, sync zh docs ([cc45249](https://github.com/vx-org/rez-next/commit/cc45249db815e80c980a32ae09dfbb905c3cc817))

## [0.4.6](https://github.com/vx-org/rez-next/compare/v0.4.5...v0.4.6) (2026-12-27)


### 🚀 Features

* add multi-repository optional and virtual package support ([eb11542](https://github.com/vx-org/rez-next/commit/eb1154286c849a342f0583380d8dea49a36938b5))
* **cache:** support read-only package caches ([11ceb3e](https://github.com/vx-org/rez-next/commit/11ceb3e5414749a57e33b8571b45bcae8d8ecb4b))
* integrate portable runtime and multi-language SDKs ([ac07c19](https://github.com/vx-org/rez-next/commit/ac07c198be4edd04a754a58125b27f637d85596f))
* **sdk:** expose extensible package metadata ([96a8351](https://github.com/vx-org/rez-next/commit/96a835139567b3e629de688a05cdccdaf2871f42))


### 🐛 Bug Fixes

* **api:** keep package metadata extensible ([3dda30b](https://github.com/vx-org/rez-next/commit/3dda30bd71f2df3b9ff9aa35d8eb2aed545f3079))
* **config:** preserve custom package path overrides ([408f66a](https://github.com/vx-org/rez-next/commit/408f66a161d0eb0a5f2872efdb5d8ed06f0185ba))
* **python:** read config sources as UTF-8 ([35b5783](https://github.com/vx-org/rez-next/commit/35b5783eb935dc1412ac3c47cf07ce8d54837f73))
* **release:** mark SDK lockfile versions ([f74c85f](https://github.com/vx-org/rez-next/commit/f74c85f87466bee0e99e71952db94f0824350ecd))
* **sdk:** resolve host CMake installations for consumer checks ([000036a](https://github.com/vx-org/rez-next/commit/000036a8a7bb21c6706ddacc499a9a92a8e0ecea))
* **windows:** accept Git Bash package paths ([5e93d75](https://github.com/vx-org/rez-next/commit/5e93d75f6ca11e3080a8e0c7de18c861bc1587d6))


### 📚 Documentation

* add configuration reference guide ([#433](https://github.com/vx-org/rez-next/issues/433)) ([f33781b](https://github.com/vx-org/rez-next/commit/f33781b88d07d349329a2025e4f7776c52d49aa6))

## [0.4.5](https://github.com/vx-org/rez-next/compare/v0.4.4...v0.4.5) (2026-12-26)


### 🐛 Bug Fixes

* **cli:** avoid double-parsing explicit filesystem repository specs ([7c27812](https://github.com/vx-org/rez-next/commit/7c27812ca2b61804880ffe679c79e14871aff238))
* **cli:** route view and search packages_path through resolve_filesystem_paths ([304975d](https://github.com/vx-org/rez-next/commit/304975dd718021e666010716c9e705a6b071ceca))
* **cli:** route view and search packages_path through resolve_filesystem_paths ([5d64ca5](https://github.com/vx-org/rez-next/commit/5d64ca54f62201a105ff3b2981566e410bc88ca6))
* harden Windows activation, TOML config loading, self-update repo, and search output ([d6180ff](https://github.com/vx-org/rez-next/commit/d6180ff3167efa898b66c454921f5816843133e1))
* **search:** route packages_path through resolve_filesystem_paths ([d1087d2](https://github.com/vx-org/rez-next/commit/d1087d26d749b3219ca553a49e880e1bc28ee0e7))
* **search:** route packages_path through resolve_filesystem_paths ([0c9e34e](https://github.com/vx-org/rez-next/commit/0c9e34e75733e4082d3772d791f290fcd4a9e0e3))
* **windows,config,cli:** fix activation pseudo-vars, TOML config loading, self-update repo, and search version display ([20574f5](https://github.com/vx-org/rez-next/commit/20574f53137d889679a5984f47ac15f5246d0e29))

## [0.4.4](https://github.com/vx-org/rez-next/compare/v0.4.3...v0.4.4) (2026-12-21)


### 🐛 Bug Fixes

* **config:** convert TOML values directly to JSON and match .toml case-insensitively ([feae1cf](https://github.com/vx-org/rez-next/commit/feae1cf4d4fdbc49969deb959bb6b600e74f81ce))
* **config:** convert TOML values directly to JSON and match .toml case-insensitively ([63059c8](https://github.com/vx-org/rez-next/commit/63059c85a14d8e54500c6fadbd922eac21c1876a))


### 📚 Documentation

* **readme:** sync MSRV badge to 1.99.0 and fix vx-org badge URLs ([#425](https://github.com/vx-org/rez-next/issues/425)) ([84513e1](https://github.com/vx-org/rez-next/commit/84513e1d722b8844ccebf651c21d49f0ab7414e0))

## [0.4.3](https://github.com/vx-org/rez-next/compare/v0.4.2...v0.4.3) (2026-12-15)


### 🐛 Bug Fixes

* **bench:** preserve artifacts and defer stale result publication ([96c52b4](https://github.com/vx-org/rez-next/commit/96c52b41e992ef21edf2be587b771efb717e793d))
* **config:** tighten override validation and add keyset contract verification ([#414](https://github.com/vx-org/rez-next/issues/414)) ([fb73af7](https://github.com/vx-org/rez-next/commit/fb73af794304f50040d856c5a08c3bea4d202e48))

## [0.4.2](https://github.com/vx-org/rez-next/compare/v0.4.1...v0.4.2) (2026-12-02)


### 🐛 Bug Fixes

* update url to address stack overflow advisory ([3f06f4c](https://github.com/vx-org/rez-next/commit/3f06f4c71f7e881951bd0a8422a087121f3c3df5))

## [0.4.1](https://github.com/vx-org/rez-next/compare/v0.4.0...v0.4.1) (2026-11-20)


### 🐛 Bug Fixes

* preserve Windows process environment ([#416](https://github.com/vx-org/rez-next/issues/416)) ([86885b9](https://github.com/vx-org/rez-next/commit/86885b96df5535cd9332a309ce1e19fe068f03f2))
* update anyhow for security advisory ([#418](https://github.com/vx-org/rez-next/issues/418)) ([36a1827](https://github.com/vx-org/rez-next/commit/36a1827d92aa7d3b101a69aae632db975e1dd086))

## [0.4.0](https://github.com/vx-org/rez-next/compare/v0.3.13...v0.4.0) (2026-11-20)


### ⚠ BREAKING CHANGES

* **repository:** nested package layouts are no longer discovered. Previously `<root>/<group>/<subgroup>/<family>/<version>` was scanned recursively; now only `<root>/<family>/<version>` is read, matching upstream rez. A nested layout such as `<root>/studio/nuke/15.0` is no longer found (`studio` is treated as the family) and `rez solve` reports the package as missing with no error.

### 🚀 Features

* add live build events and plugins ([09fdc2c](https://github.com/vx-org/rez-next/commit/09fdc2ce65fc57bd276fe1f110fa3b995c31e564))
* add self-update command and update README with badges and install instructions ([#117](https://github.com/vx-org/rez-next/issues/117)) ([a967b93](https://github.com/vx-org/rez-next/commit/a967b93b525cfe7a87e1d7e091bcff8f5ecc0b55))
* align Rez CLI and Python APIs ([5928fe5](https://github.com/vx-org/rez-next/commit/5928fe51f31fe6a60cc82dc2ba2e0f6a0c2ddd25))
* align Rez environment and archive contracts ([#415](https://github.com/vx-org/rez-next/issues/415)) ([e7ab5d9](https://github.com/vx-org/rez-next/commit/e7ab5d93da36cce5912702eea59fafb7f07f5d0b))
* **build:** expose release_with_vcs as a public release SDK ([604954c](https://github.com/vx-org/rez-next/commit/604954c92176aa853ac5b3f947322b3fb4ab035e))
* **config:** project config lookup and schema/validate/where subcommands ([#380](https://github.com/vx-org/rez-next/issues/380)) ([24f40d2](https://github.com/vx-org/rez-next/commit/24f40d2c2cb04327590d810e9363e99556ffa31d))
* **core:** expose package metadata constants ([eee9964](https://github.com/vx-org/rez-next/commit/eee99641ab53922a55d307279d87eb40b661dbc6))
* **deprecations:** add RezDeprecationWarning and warn helper ([7ca7669](https://github.com/vx-org/rez-next/commit/7ca76692e3bcbdf5309acef2c13097912d58b403))
* **deprecations:** expose deprecation bindings ([dd46dd5](https://github.com/vx-org/rez-next/commit/dd46dd5c10e464b287bfcab72322f8050e7387be))
* **deps:** upgrade dependencies + Python 3.7 CI + E2E tests + auto-improve Cycles 70-90 ([0aa7024](https://github.com/vx-org/rez-next/commit/0aa70242ee844d17791255dd323c8466a9405ba7))
* expose strict runtime SDK for package consumers ([#307](https://github.com/vx-org/rez-next/issues/307)) ([e500ac9](https://github.com/vx-org/rez-next/commit/e500ac92abf5199c0df0fb959323a8249d80500d))
* harden production release contracts ([ab1dbc1](https://github.com/vx-org/rez-next/commit/ab1dbc1b90a4690681cfff596e7270ee34bc9729))
* **logging:** Cycle 35 — replace eprintln! with tracing::warn! in library code [iteration-done] ([5f96bac](https://github.com/vx-org/rez-next/commit/5f96bac806e886a70d7449899877bf77d33a2221))
* merge auto-improve branch ([22c9ba8](https://github.com/vx-org/rez-next/commit/22c9ba8954265f1c0efe70352e9d98fbe9e07539))
* **package_cache:** add cache capacity helpers ([3ea2d48](https://github.com/vx-org/rez-next/commit/3ea2d485fda92a74adb2e6476c0c5833260f71c9))
* **package_cache:** add PackageCache and VariantHandle ([3cc2471](https://github.com/vx-org/rez-next/commit/3cc2471184ff7d9d34d2ebc48550d4aa1a5cc335))
* **package_order:** add package order bindings ([e63e2d4](https://github.com/vx-org/rez-next/commit/e63e2d42bb08f601e8cd53f7fbb4d94212d8b519))
* **package_py_utils:** add requirement expansion helpers ([bf3a552](https://github.com/vx-org/rez-next/commit/bf3a5529bd58b2ff1734f58b1fba5057e7234603))
* **package_remove:** expose package removal bindings ([0c9bdb2](https://github.com/vx-org/rez-next/commit/0c9bdb265078bf61b937e2dcb2739cd65d4460ff))
* **package_resources:** expose package resources bindings ([18ee330](https://github.com/vx-org/rez-next/commit/18ee330552ad15f7c61a34b4b8098d8b9fc44d38))
* **package_search:** expose package search bindings ([8988743](https://github.com/vx-org/rez-next/commit/898874356f2c8d2fc6430566e367d1510278344b))
* **package:** add DeveloperPackage path support ([fb66233](https://github.com/vx-org/rez-next/commit/fb662332c32fb5a814d988c1ff879f40683bf79d))
* **package:** add package serialization helpers and mutators ([26a2e93](https://github.com/vx-org/rez-next/commit/26a2e9357759abdb4c739772014eb4565ee38307))
* **python:** add command module Python bindings (Cycle 328) ([3f154a0](https://github.com/vx-org/rez-next/commit/3f154a0874b84d3a287ea758a13075f38187ac65))
* **python:** add py_read_package_data() binding to serialise module ([8a9e0ab](https://github.com/vx-org/rez-next/commit/8a9e0ab2496714d06bbbbcaef18c0f6988726bc8))
* **python:** enhance test module with PackageTestRunner and PackageTestResults ([99eb614](https://github.com/vx-org/rez-next/commit/99eb614b1a70994bf5729fc4e30f298b61865df6))
* **release-hook:** add EmailHook and WebHook built-in implementations (Cycle 303) ([7d2560e](https://github.com/vx-org/rez-next/commit/7d2560e7a9d968e2f8e8b97fe5adbf447f6c1f34))
* **release:** squash merge auto-improve into v0.3.0 ([15df936](https://github.com/vx-org/rez-next/commit/15df9369f084309f1b742d9c5a1219d77d3b939c))
* **repository:** Cycle 63 — support package.py in FileSystemRepository + variants tests + split filesystem tests [iteration-done] ([a70d978](https://github.com/vx-org/rez-next/commit/a70d97858461d9be10b5b7b45c3e04f3f75162b7))
* **repository:** parse upstream type@location repository specs and bridge the upstream-faithful repository ([#381](https://github.com/vx-org/rez-next/issues/381)) ([a24f2f1](https://github.com/vx-org/rez-next/commit/a24f2f1f85c4d863f7bb01b61d554af914b5054a))
* **serialise:** add read_package_data() function to deserialise from file ([340c55f](https://github.com/vx-org/rez-next/commit/340c55f524378a2ec2764caf0cd910ea9d07cfae))
* **serialise:** align package serialisation with Rez ([1b08046](https://github.com/vx-org/rez-next/commit/1b080469b863e08155c0b533758e49adb145de7f))
* squash merge auto-improve (Cycle 64-68) — solver/context/build tests, bind/repo refactors, Python binding improvements, fmt fixes ([fa4cbd3](https://github.com/vx-org/rez-next/commit/fa4cbd3424de013b31568c504a542baadec48c07))
* squash merge auto-improve branch - solver tests, benchmarks, cleanup ([8eb4d28](https://github.com/vx-org/rez-next/commit/8eb4d28b4cd400e252a15abd07507b608655e9c1))
* **types:** mark package as typed ([5f0c714](https://github.com/vx-org/rez-next/commit/5f0c7149ba0552835ac1e1ba9a7e726815eb8e3c))
* **util:** add command module with execute_command and tests (Cycle 328) ([a52084c](https://github.com/vx-org/rez-next/commit/a52084c0e925dbf673dad60a1658fb43a1f8c390))
* **util:** expose base26 helpers ([cbc29fb](https://github.com/vx-org/rez-next/commit/cbc29fb6c276d557fe46325e5d1e9e527ab0ec22))
* **util:** expose system helpers ([3aebf60](https://github.com/vx-org/rez-next/commit/3aebf6036357b58560c3bda3016ed329106d64bc))
* **utils:** add filesystem utilities and Python bindings (Cycle 304) ([c7595ac](https://github.com/vx-org/rez-next/commit/c7595ace1034ed27c0fb21950fb5e0af8e1fa491))
* **vcs:** add VCS release bindings ([1ad9362](https://github.com/vx-org/rez-next/commit/1ad936266a301af6e6002874b2a27996ac45ec9d))
* **version:** improve token comparison + 6 prerelease ordering tests (Cycle 29) [iteration-done] ([d902406](https://github.com/vx-org/rez-next/commit/d90240662cd2097c7daa482ddcf95f920c681497))
* **vx:** expose the release workflow as a vx extension ([d551da3](https://github.com/vx-org/rez-next/commit/d551da31f016eb88abf437e0460cf67b5ebb83ba))


### 🐛 Bug Fixes

* Fix:  ([49ad6c5](https://github.com/vx-org/rez-next/commit/49ad6c5ae3230d73b26b99d511bb1567185c5fd8))
* activate rez environments through shell scripts ([4f829bb](https://github.com/vx-org/rez-next/commit/4f829bbc329b73453b112a19c47adc42dafb8b36))
* align inplace test semantics ([541fcc5](https://github.com/vx-org/rez-next/commit/541fcc5544f81c1aeb091824d1edb2fda7b51928))
* align release targets and Python support ([dd3fe81](https://github.com/vx-org/rez-next/commit/dd3fe814926a1c2591836c1373f84ef118242913))
* avoid cache stats deadlock ([63429a4](https://github.com/vx-org/rez-next/commit/63429a438add6347fc420602470ec4f59e334601))
* **bench:** isolate Criterion identities and reject duplicate results ([d3289a4](https://github.com/vx-org/rez-next/commit/d3289a425d94bc40b45e340089adab748f8b76f5))
* **build:** prevent script-mode side effects and recursive staging copies ([8215605](https://github.com/vx-org/rez-next/commit/82156050818a8b35e1f3f5c54fc40e17ece7c985))
* **build:** vendor build_plugins.py so rez-next-build can be packaged ([ec07958](https://github.com/vx-org/rez-next/commit/ec07958ed7871131c6829a51b7fb211e8a5a580b))
* **build:** vendor build_plugins.py so rez-next-build can be published to crates.io ([a88317d](https://github.com/vx-org/rez-next/commit/a88317dfca1d5df8e54f25d7af2ecd94cc62f84b))
* **ci:** correct maturin build and add comprehensive e2e tests ([#140](https://github.com/vx-org/rez-next/issues/140)) ([6e91278](https://github.com/vx-org/rez-next/commit/6e9127871763b7bdfca6de8703ed57e7a1846eea))
* **ci:** drop --release from maturin develop to avoid --include-debuginfo/--strip conflict ([da8442e](https://github.com/vx-org/rez-next/commit/da8442e1d4c8844cf1ad3bbd0e419ee7840c80fb))
* **ci:** eliminate duplicate release runs and enable PyPI wheel publishing ([49ad6c5](https://github.com/vx-org/rez-next/commit/49ad6c5ae3230d73b26b99d511bb1567185c5fd8))
* **ci:** ensure x86_64-pc-windows-gnu target installed for active toolchain ([db63a91](https://github.com/vx-org/rez-next/commit/db63a9167f678186390a1191ff8dff29e892079b))
* **ci:** publish Python wheels to PyPI from release workflow ([35fafa6](https://github.com/vx-org/rez-next/commit/35fafa6023433e392cff91243dffdcdaa9d06000))
* **ci:** remove global strip=true from pyproject.toml to fix maturin develop abi3 conflict ([28c2694](https://github.com/vx-org/rez-next/commit/28c269463d50a1547b718a97167f8dc7c30cc151))
* **ci:** resolve win-msvc test race, security audit permissions, and yanked dep ([#113](https://github.com/vx-org/rez-next/issues/113)) ([9ba145b](https://github.com/vx-org/rez-next/commit/9ba145b7134a5abdf7bee2a4aa494fd932b8b818))
* **ci:** rustfmt format all files and regenerate Cargo.lock to fix checksum mismatch ([05f6492](https://github.com/vx-org/rez-next/commit/05f6492dbde81a2cf2a9da520c1c05f1d235b3bf))
* **ci:** squash auto-improve branch + fix duplicate release pipeline ([d1045c0](https://github.com/vx-org/rez-next/commit/d1045c0ac49dd8bb04fc983e0afa5338fd0661e9))
* **ci:** stabilize cross-platform test compatibility ([e5bcbca](https://github.com/vx-org/rez-next/commit/e5bcbcaa2890e539a4e93ae638696eca4516b60e))
* **ci:** support python 3.9 and platform paths ([2b8ef02](https://github.com/vx-org/rez-next/commit/2b8ef025acfcdcfcb580b6ecf4a00d24b30dd681))
* **config:** align native loader environment precedence ([3629d67](https://github.com/vx-org/rez-next/commit/3629d673fd58a04aac599583b856fea3aefdca71))
* **config:** align StrList environment parsing with upstream Rez ([#383](https://github.com/vx-org/rez-next/issues/383)) ([55ddc5c](https://github.com/vx-org/rez-next/commit/55ddc5ccd244cc407cafcbe3fb0f1873e921d579))
* **config:** apply layered config files and define keys in one registry ([56c0bfb](https://github.com/vx-org/rez-next/commit/56c0bfb8fd9920b8b9ff5e14455e57aea96acce7))
* **config:** prefer plain Rez environment overrides over JSON ([5e17de1](https://github.com/vx-org/rez-next/commit/5e17de1a2ac0330632194985e0a6855c29fad041))
* **config:** reject malformed env overrides and merge cache overrides ([#378](https://github.com/vx-org/rez-next/issues/378)) ([9905452](https://github.com/vx-org/rez-next/commit/9905452e8d003930e929923bbbeac42db06dec6b))
* **deps:** Cycle 79 — fix Windows path separator bug, pyo3/bincode/whoami v2 migration, list_bound_packages_in contract tests [iteration-done] ([5304bc9](https://github.com/vx-org/rez-next/commit/5304bc9c77e5f95fe3cf7887f661f41887000332))
* **deps:** update quinn-proto to 0.11.18 for security advisories ([#386](https://github.com/vx-org/rez-next/issues/386)) ([9439804](https://github.com/vx-org/rez-next/commit/9439804cb785280f1dd2b109cdee4323d32a7e1e))
* **deps:** update rust crate base64 to 0.23 ([#252](https://github.com/vx-org/rez-next/issues/252)) ([f612e94](https://github.com/vx-org/rez-next/commit/f612e945e710e7dba224e51cc712cf52b59abd8e))
* **deps:** update rust crate bincode to v3 ([f360f7d](https://github.com/vx-org/rez-next/commit/f360f7d169c07def4f05626df3121a15c7f4a312))
* **deps:** update rust crate dirs to v7 ([#294](https://github.com/vx-org/rez-next/issues/294)) ([1eff7f5](https://github.com/vx-org/rez-next/commit/1eff7f51e3b3c440b8f788ba35cf22a6b7751149))
* **deps:** update rust crate pyo3 to 0.28 ([861bbe3](https://github.com/vx-org/rez-next/commit/861bbe30ec88c77c2cdf102c28f8613155ff5172))
* **deps:** update rust crate pyo3 to 0.29 ([#203](https://github.com/vx-org/rez-next/issues/203)) ([0401e25](https://github.com/vx-org/rez-next/commit/0401e25a716392cbcf354d9e65c0d9b277c4a309))
* **deps:** update rust crate sha2 to 0.11 ([215870b](https://github.com/vx-org/rez-next/commit/215870bef3aac47e1a11f9ed5702ecae38a6c76a))
* **deps:** update rust crate whoami to v2 ([2749f2b](https://github.com/vx-org/rez-next/commit/2749f2b286229cbd20d19ad096fe5957ac364429))
* **deps:** update rust crate windows-sys to 0.61 ([cd1f2c2](https://github.com/vx-org/rez-next/commit/cd1f2c21ae18a2124714fd5e75cde14f0a51fe3c))
* **deps:** update rust crate zip to v8 ([#181](https://github.com/vx-org/rez-next/issues/181)) ([f2cb221](https://github.com/vx-org/rez-next/commit/f2cb221cce7546e869803a1b0dc7f2c42f0960e5))
* **docs,ci:** remove private-intra-doc-links in python_ast_parser; create venv before maturin develop in CI ([a02ffc7](https://github.com/vx-org/rez-next/commit/a02ffc736f2fba7217f7160bc33083ae2732ce61))
* **docs,ci:** strip=false in pyproject.toml; remove private-intra-doc-links in bind/mod.rs ([cd9e9dc](https://github.com/vx-org/rez-next/commit/cd9e9dcce6b9695be42400fc07df237541aaa719))
* enforce variant build and test contracts ([76bc8c9](https://github.com/vx-org/rez-next/commit/76bc8c9b51f88f5c5633cec74d42360271961034))
* **exceptions:** align exception classes with Rez ([d1a7b35](https://github.com/vx-org/rez-next/commit/d1a7b35c67e92eafa3c811adb7d2b92e083ee2e7))
* **exceptions:** import native exception bindings ([ecf1101](https://github.com/vx-org/rez-next/commit/ecf11015da4e37df8aa38843b684150bd5855b9b))
* execute package aliases in rez env ([241861b](https://github.com/vx-org/rez-next/commit/241861b9733f904bdb18d784be0f9fd165e830b8))
* harden builds and Windows validation ([7120100](https://github.com/vx-org/rez-next/commit/71201001e320a1a3f605675b79fc752ec4e2cc69))
* harden cross-platform build validation ([f562ae7](https://github.com/vx-org/rez-next/commit/f562ae7c82d644b1a62c99a1aadc0c7cd72fc1d3))
* **init:** load native module and add module entrypoint ([983e9d4](https://github.com/vx-org/rez-next/commit/983e9d40fd4865e66c2dccf584ea2883162b55f6))
* isolate security audit toolchain ([f82e633](https://github.com/vx-org/rez-next/commit/f82e63356d0941027596badfa5ec1c032f97affb))
* **package_search:** terminate reverse dependency traversal ([99302e5](https://github.com/vx-org/rez-next/commit/99302e584f6fe3a47792dcc6a8191d135247fac1))
* **package:** Cycle 83 — migrate bincode 1.3 -&gt; 2.0 with serde compat API [iteration-done] ([e380396](https://github.com/vx-org/rez-next/commit/e380396ae664da23da23649cdc2a957dd08a3baa))
* **package:** include missing fields in package.py output ([e38953f](https://github.com/vx-org/rez-next/commit/e38953fb2a623f3bd672e036ab639c92024bf85a))
* parse grouped benchmark results ([830982d](https://github.com/vx-org/rez-next/commit/830982d186f43924658b4c76edde6f096b1649a7))
* **pip:** Cycle 39 — replace silent stubs with NotImplementedError; delete dead optimized_solver [iteration-done] ([e0046ff](https://github.com/vx-org/rez-next/commit/e0046ff02e119a1988ff5ebaf0fe6db015ed3684))
* preserve benchmark result publishing ([47fe0ed](https://github.com/vx-org/rez-next/commit/47fe0edf3f7906a10acf88ea6b12b12bb1750b2d))
* preserve canonical package layouts and command environments ([#311](https://github.com/vx-org/rez-next/issues/311)) ([1d53d7a](https://github.com/vx-org/rez-next/commit/1d53d7ab53ea91b93f71cfa47b7017ac5b88022d))
* preserve plugin archive permissions ([af225ff](https://github.com/vx-org/rez-next/commit/af225ff1ea594081edc0e0df5ea7e26ebc0a5a8b))
* preserve Unix runtime contracts ([5010eae](https://github.com/vx-org/rez-next/commit/5010eaea7f95a84ddd2e196838c0bf824b25bfc8))
* **python:** align pymodule name with maturin module-name config ([f2a8b4c](https://github.com/vx-org/rez-next/commit/f2a8b4cfa0e6b386281fc99e3fce93137db17b05))
* **python:** ensure _native extension initialized before submodule import in all shim files ([5c702d6](https://github.com/vx-org/rez-next/commit/5c702d6f1aa0c4549cf5a47d54fdf6688d08e146))
* **python:** fix import rez_next and complete module (Cycle 244) ([#141](https://github.com/vx-org/rez-next/issues/141)) ([39da1c0](https://github.com/vx-org/rez-next/commit/39da1c01e6f028b295604d2f1888201989014836))
* **python:** load configuration values and reject partial resolved contexts ([f03716f](https://github.com/vx-org/rez-next/commit/f03716f36387324c6095ab11ab0bbc3d9addf300))
* **python:** register pyo3 submodules in sys.modules for dotted-path imports ([87cda78](https://github.com/vx-org/rez-next/commit/87cda787f61049840ff240cf549960ab73094cd2))
* reject unsupported package definitions ([ea7d78f](https://github.com/vx-org/rez-next/commit/ea7d78fb4c5becce5c05a1b73c7786b836f1f96c))
* **release:** create the VCS tag only after a successful release ([fa39b56](https://github.com/vx-org/rez-next/commit/fa39b56e75485efc98ef4ec82afa52d11f42ec95))
* **release:** keep an existing tag instead of failing to re-create it ([b7a5ca9](https://github.com/vx-org/rez-next/commit/b7a5ca95c49134878a732ca84249d926d6e6122a))
* repair release version synchronization ([01df2b3](https://github.com/vx-org/rez-next/commit/01df2b3ebbd85f1297fd07e50bfbcbb3478ce7c0))
* report Unix symlink creation errors ([59faa04](https://github.com/vx-org/rez-next/commit/59faa04cc5cd2b2ded0d4802592c5ffe3d65c70b))
* **repository:** count versioned package stats ([c28ed99](https://github.com/vx-org/rez-next/commit/c28ed9958dc4f088a3bfeaffd0dda28c487a3f57))
* **repository:** Cycle 69 — SIMDPatternMatcher exact filename matching + 12 precision tests [iteration-done] ([97de9e9](https://github.com/vx-org/rez-next/commit/97de9e9b0b9b4a9ae07e94388a0b2408a92b96c6))
* **repository:** Cycle 83c — unify SimpleRepository multi-format scanning via PACKAGE_FILENAMES [iteration-done] ([53abfa1](https://github.com/vx-org/rez-next/commit/53abfa1effa6661607ca19f29a539f704075d8ab))
* **repository:** keep identifier-shaped paths out of the typed-spec branch ([800de98](https://github.com/vx-org/rez-next/commit/800de988684d7bce396b5b69f028444b446483ce))
* **repository:** keep identifier-shaped paths out of the typed-spec branch ([e93866b](https://github.com/vx-org/rez-next/commit/e93866b58848f0237977c9509c2c72e1330fe350))
* **repository:** report unknown package repository types in packages_path ([9edf85d](https://github.com/vx-org/rez-next/commit/9edf85d9755f1f0c5ecc50b0a94ec62bd2d01c96))
* **repository:** report unknown package repository types in packages_path ([2425c7d](https://github.com/vx-org/rez-next/commit/2425c7d028d049a7734ccc6594b268aeee183dae))
* resolve issues 108, 109, 110 - test markers and performance monitoring ([#111](https://github.com/vx-org/rez-next/issues/111)) ([7a0bf9c](https://github.com/vx-org/rez-next/commit/7a0bf9c291594c908f0151103a80e9e63b6e98d3))
* respect POSIX shell detection ([9550481](https://github.com/vx-org/rez-next/commit/955048133dac3bd4b7d6a736302ff5b002749c36))
* **rex:** Cycle 62 — stop() now aborts action processing + split executor tests [iteration-done] ([c4ba991](https://github.com/vx-org/rez-next/commit/c4ba9910f87648a5a473af78e9823cb8e7cfaa0f))
* **serialise:** fix typo and add Python tests for serialise_ module (Cycle 302) ([4929df7](https://github.com/vx-org/rez-next/commit/4929df7b2970a21878abe3d1d8481bebbbc20541))
* set rez build source path env ([c396c40](https://github.com/vx-org/rez-next/commit/c396c4088cc5e535f3f9993eb48c7be0cf627a0e))
* **solver:** RezCoreError::SolverError -&gt; Solver + test(solver,platform): add 12 new tests [iteration-done] ([2534c3b](https://github.com/vx-org/rez-next/commit/2534c3b447aefd38ac90dc0a8239048ce7f5d25d))
* stabilize release ci checks ([67f7185](https://github.com/vx-org/rez-next/commit/67f718537565a91c47098a3e34be25fa586a8bfb))
* support Cargo workspace releases ([900496d](https://github.com/vx-org/rez-next/commit/900496d8defc59b1c563e7125d30437e0d6cfa3a))
* support Python 3.9 annotations ([0a501d7](https://github.com/vx-org/rez-next/commit/0a501d70453d07c8669ee856d221cd2f4da860cc))
* support standard rez build env vars ([9f3c54a](https://github.com/vx-org/rez-next/commit/9f3c54a518a299223e796941d3db60a39b7d7f1e))
* support workspace release automation ([eae067a](https://github.com/vx-org/rez-next/commit/eae067a056e36f80708f85c5b72fb52d937be377))
* **tests:** Cycle 38b — eliminate all clippy warnings (0 warnings) ([131a0bb](https://github.com/vx-org/rez-next/commit/131a0bb235504378ea8f028c4e029a00cf45ff58))
* update python build bindings ([ca5c295](https://github.com/vx-org/rez-next/commit/ca5c295ec42e121774c7c8295043cb77e1c19b6f))
* update vulnerable transitive dependencies ([30c9b87](https://github.com/vx-org/rez-next/commit/30c9b872e2826ea3319aa8e777114899060e7538))
* **util:** gate Windows-only test import ([21f27de](https://github.com/vx-org/rez-next/commit/21f27dedc8e8d591cc3d85b61952baa1a2b1b6a7))
* **version:** Cycle 38 — implement rez-compatible alpha&lt;numeric token ordering [iteration-done] ([68cb73d](https://github.com/vx-org/rez-next/commit/68cb73db055e137124a968d204b426edb61fc7e4))
* **vx:** refuse to re-release an existing version ([b2d639c](https://github.com/vx-org/rez-next/commit/b2d639c6965c35aa37dc5976356b4f07d9590443))
* **vx:** stop --dry-run from silently becoming a real release ([196dc95](https://github.com/vx-org/rez-next/commit/196dc9567b6791ee59dc29e3617f0242d57a99e8))


### ⚡ Performance

* **repository:** Cycle 64 — pre-compile exclude regexes in RepositoryScanner + sort list_packages/get_package_names + concurrent FS tests [iteration-done] ([1ef79ab](https://github.com/vx-org/rez-next/commit/1ef79abf189a742a89e85e3915fe1ffdade33d56))
* **rex:** cache RexParser to eliminate redundant regex compilation ([#114](https://github.com/vx-org/rez-next/issues/114)) ([1ceb5be](https://github.com/vx-org/rez-next/commit/1ceb5be9179fcbfe63ae495add026824a29b86d3))


### 📚 Documentation

* add AI agent documentation (AGENTS.md, llms.txt, etc.) ([3daf193](https://github.com/vx-org/rez-next/commit/3daf1932340d184ce0e3c324fc4d35dadb738398))
* add llms.txt/llms-full.txt, update AGENTS.md/CLAUDE.md/GEMINI.md with corrected crate count, version, and module references ([#185](https://github.com/vx-org/rez-next/issues/185)) ([494f6c3](https://github.com/vx-org/rez-next/commit/494f6c3fc00b41e16885275dd8276666454c4b1e))
* **api-stability:** define public API contract and gate it in CI ([5880a47](https://github.com/vx-org/rez-next/commit/5880a47f2eb5486479663dc9f4ed73274105f8f2))
* **api-stability:** resolve stable-surface/exclusion overlap ([#274](https://github.com/vx-org/rez-next/issues/274)) ([000ac45](https://github.com/vx-org/rez-next/commit/000ac45e81e52cb9af14affd45bc40b61d4aa0af))
* **build:** correct release SDK contract claims that code does not support ([e6b49ec](https://github.com/vx-org/rez-next/commit/e6b49ec5d44b58fae04010ca44c0a44094eb1041))
* comprehensive doc refresh - add 19 missing modules, fix counts ([bfcfcef](https://github.com/vx-org/rez-next/commit/bfcfcef741915bd5da2fc9d2da8f577bd6f94864))
* comprehensive doc refresh - fix submodule counts, add missing modules, improve disclosure chain ([a893379](https://github.com/vx-org/rez-next/commit/a8933799a3fef10d040e7d1ec1d3c5c1ff59b141))
* **contributing:** document the release PR draft workflow ([#393](https://github.com/vx-org/rez-next/issues/393)) ([e33eced](https://github.com/vx-org/rez-next/commit/e33eced50873cb4f5097f4631ee6d77cdc59dcc5))
* **contributing:** state that clearing the release PR draft is durable ([#396](https://github.com/vx-org/rez-next/issues/396)) ([1176dfa](https://github.com/vx-org/rez-next/commit/1176dfabaa5a8317b8088ece5807d59cd4613647))
* define the public API stability contract, gate it in CI, and fix PyVersion drift ([1a787a1](https://github.com/vx-org/rez-next/commit/1a787a1d3c314a0438b8ffc9e6a4eab5be6bd681))
* define the public API stability contract, gate it in CI, and fix PyVersion drift ([#271](https://github.com/vx-org/rez-next/issues/271)) ([1a787a1](https://github.com/vx-org/rez-next/commit/1a787a1d3c314a0438b8ffc9e6a4eab5be6bd681))
* fix module count from 41 to 40 across all docs (Run [#4](https://github.com/vx-org/rez-next/issues/4)) ([b42ec33](https://github.com/vx-org/rez-next/commit/b42ec33cd2d601000e8ba38eae2abaf604d28a2c))
* fix module counts - remove 30 non-existent modules from all tables ([637ab87](https://github.com/vx-org/rez-next/commit/637ab87835cc182bc905c418e8cc2edae1f1b9a5))
* fix module counts and remove non-existent modules from all tables ([#190](https://github.com/vx-org/rez-next/issues/190)) ([637ab87](https://github.com/vx-org/rez-next/commit/637ab87835cc182bc905c418e8cc2edae1f1b9a5))
* fix module counts and remove non-existent modules from tables ([bbdb14d](https://github.com/vx-org/rez-next/commit/bbdb14d3b64a1d5298509483349383d5bca736ae))
* fix outdated module/test counts and add CLI info (Run [#3](https://github.com/vx-org/rez-next/issues/3)) ([1b7776a](https://github.com/vx-org/rez-next/commit/1b7776afc1f5b31f7be9e6eaab0837e61d3f823e))
* fix PyVersion/PyVersionRange drift in Python examples ([ba20b32](https://github.com/vx-org/rez-next/commit/ba20b321d7aac086d5a791d216e80554d46e9753))
* **readme:** mark project as experimental Rust rewrite ([5afcc2e](https://github.com/vx-org/rez-next/commit/5afcc2eca5003f0ef50840dff03bbc96847d4860))
* update documentation to reflect current project state (20 crates, 58 submodules) ([aec5918](https://github.com/vx-org/rez-next/commit/aec5918ae392a9580c7b820c1a846a03761aa9a7))


### ⚙️ Configuration

* surface upstream settings that the Rust binary silently dropped ([#377](https://github.com/vx-org/rez-next/issues/377)) ([bb7b9fe](https://github.com/vx-org/rez-next/commit/bb7b9fefa985e136505eb28e7ba495fcbb60d31c))


### ♻️ Refactoring

* **bind:** Cycle 66 — split bind.rs (892L) into bind/{mod,detect,package_gen,utils,tests}.rs + 29 new boundary tests [iteration-done] ([f4fc0ca](https://github.com/vx-org/rez-next/commit/f4fc0caa6a4736be695181844c647e9c5fb932f7))
* **build:** Cycle 42 — split systems.rs (1329L) into 7 sub-modules [iteration-done] ([476facc](https://github.com/vx-org/rez-next/commit/476facccd9120921dd056482f1fdf8799b1066db))
* **build:** Cycle 80c — extract cmd_builder, remove shell-specific strings [iteration-done] ([a5b8b90](https://github.com/vx-org/rez-next/commit/a5b8b90b670d3b06230ceff41ec0b884311324b6))
* **cli:** Cycle 40 — extract expand_home/parse_timestamp to cli::utils [iteration-done] ([71ca72b](https://github.com/vx-org/rez-next/commit/71ca72bfe75c72874e6783193363b83c4bc07e2d))
* **cli:** Cycle 84 — split pkg_cache and search_v2 into focused submodules [iteration-done] ([5cebcf7](https://github.com/vx-org/rez-next/commit/5cebcf7a50e2b09b7b38a7441af25f24339ca486))
* **cli:** Cycle 85 — deduplicate path helpers in build.rs; expand filter.rs tests [iteration-done] ([f461318](https://github.com/vx-org/rez-next/commit/f4613187d93edbc020070842d10fd8fda52cc94d))
* **context:** Cycle 50 — split tests.rs (1374L) into 9 focused sub-modules [iteration-done] ([4aa3b1d](https://github.com/vx-org/rez-next/commit/4aa3b1d19155cdcb42e96c9161d8c50b334e71e6))
* **package,repository:** Cycle 65 — split oversized files into submodules + HashSet O(1) include_filenames in scanner [iteration-done] ([a3f103c](https://github.com/vx-org/rez-next/commit/a3f103c1816287eaf9ee519373f86efc343bf9b0))
* **package:** Cycle 41 — split python_ast_parser.rs (1395L) into 5 sub-modules [iteration-done] ([4357c16](https://github.com/vx-org/rez-next/commit/4357c163516f5569807001b99570081078a0d931))
* **package:** Cycle 53 — split serialization.rs (1454L) into 5 sub-modules [iteration-done] ([60613c9](https://github.com/vx-org/rez-next/commit/60613c91985fec3c4d26f8a41811100361e17ff4))
* **python:** Cycle 52 — split lib.rs (1655L→490L) into 6 focused function modules [iteration-done] ([f312c32](https://github.com/vx-org/rez-next/commit/f312c32e64fcfbf6deca471cea277c80a40fd948))
* **python:** Cycle 82 — shared Tokio runtime, fix get_tools() path, cross-platform REZ_CONTEXT_FILE [iteration-done] ([f688da0](https://github.com/vx-org/rez-next/commit/f688da01ac2ec11b97b505c52a9d571bca4c335f))
* **python:** Cycle 83b — extract shared runtime module, fix all per-call Runtime::new() in bindings [iteration-done] ([199dac4](https://github.com/vx-org/rez-next/commit/199dac40e158893bc89d4b2b7f153a5d08603fd0))
* remove legacy Rez utils mirror ([7907a17](https://github.com/vx-org/rez-next/commit/7907a17264b015d116e2b2b13db00b5ab64c13b0))
* remove legacy YAML package support ([2bb3832](https://github.com/vx-org/rez-next/commit/2bb3832ec308f81668a8755e8ea63c37754e7024))
* **repository:** consolidate the two filesystem repository implementations ([4cf3237](https://github.com/vx-org/rez-next/commit/4cf3237cc3cf5379c2e902a4e61d015e14806bc4)), closes [#362](https://github.com/vx-org/rez-next/issues/362)
* **repository:** Cycle 70 — extract HP scanner tests + REZ_PACKAGE_FILENAMES DRY [iteration-done] ([ac60f2a](https://github.com/vx-org/rez-next/commit/ac60f2ad998dcde3b7fa2b49df24bf5dc09e7f51))
* **repository:** Cycle 80b — rename PrefetchPredictor tests to explicit smoke tests [iteration-done] ([d93c08e](https://github.com/vx-org/rez-next/commit/d93c08e8e3e82d861e7d89e9ca67f0abe628eb0e))
* simplify package test discovery ([670c287](https://github.com/vx-org/rez-next/commit/670c2875c5ce6d2710ae033b7ece5213d54ce4ef))
* **solver:** Cycle 51 — extract ResolutionState + split dependency_resolver tests (1260L→308L) [iteration-done] ([c3d50f3](https://github.com/vx-org/rez-next/commit/c3d50f38e1e94a966abea651cbc53df96b5e72c0))
* **tests:** Cycle 31+32 — split oversized test files into &lt;=1000-line modules [iteration-done] ([27dcc4b](https://github.com/vx-org/rez-next/commit/27dcc4b143c0523db5c9f4e88e91b19d61df9816))
* **tests:** Cycle 36 — extract shared build_test_repo into solver_helpers.rs [iteration-done] ([888a467](https://github.com/vx-org/rez-next/commit/888a46763b828dcd2c4dd876b0ed8352c872132b))
* **tests:** Cycle 71 — split 3 oversized integration test files [iteration-done] ([b4de88c](https://github.com/vx-org/rez-next/commit/b4de88c9d88829e3637973b0a3492bb8cae5a250))
* **tests:** Cycle 72 — split rez_compat_context_tests (985L-&gt;674L) + new rez_compat_context_bind_tests (336L, 13 tests) + accept cleanup-agent improvements [iteration-done] ([3ae4673](https://github.com/vx-org/rez-next/commit/3ae467375dc473e36a5975c906c2bd0ff76cb4ba))
* **tests:** Cycle 73 — split rez_compat_solver_tests (943L) into 3 focused files: solver (228L), package_commands (225L), requirement (316L) [iteration-done] ([132ec43](https://github.com/vx-org/rez-next/commit/132ec4381e6dc5166c31fc73daf2f4a4289938bd))
* **tests:** Cycle 74 — split real_repo_integration (1000L) into 3 focused files: scan+parse (363L), resolve (403L), context+e2e (407L) [iteration-done] ([dfa5d7f](https://github.com/vx-org/rez-next/commit/dfa5d7f4fa16ae3d78cd00b2946a68dac8482109))
* **tests:** Cycle 75 — split rez_compat_late_tests (942L) into 3 focused files: activation (451L), config (140L), diff_status (257L) [iteration-done] ([72430ad](https://github.com/vx-org/rez-next/commit/72430adb2aebc403e82cb14d1e6c7ed211dd757b))
* **tests:** Cycle 76 — split rez_solver_graph_tests (941L) + rez_solver_platform_tests (924L) into 4 focused files [iteration-done] ([41b84a0](https://github.com/vx-org/rez-next/commit/41b84a0a7c5e1b5ec12e75473fb4d33ec71d8b9a))
* **tests:** Cycle 77 — delete 3 empty migration shells + remove 4 overlapping cycle tests from compat [iteration-done] ([ac74b64](https://github.com/vx-org/rez-next/commit/ac74b644cfae0236ee6d288ac3875eb153d17efe))
* **tests:** Cycle 80 — extract shared real_repo helpers, expand .gitignore [iteration-done] ([718697b](https://github.com/vx-org/rez-next/commit/718697b0b5a37e9b1a3b2615f2bb3905788cbf30))
* **version:** Cycle 54 — split range.rs (1187L→767L) tests into range_tests.rs [iteration-done] ([9a09103](https://github.com/vx-org/rez-next/commit/9a09103e7c3cc803b967284107af9f21cfa635fb))

## [0.3.12](https://github.com/vx-org/rez-next/compare/v0.3.11...v0.3.12) (2026-10-13)


### 🚀 Features

* **repository:** parse upstream type@location repository specs and bridge the upstream-faithful repository ([#381](https://github.com/vx-org/rez-next/issues/381)) ([a24f2f1](https://github.com/vx-org/rez-next/commit/a24f2f1f85c4d863f7bb01b61d554af914b5054a))


### 🐛 Bug Fixes

* **config:** align StrList environment parsing with upstream Rez ([#383](https://github.com/vx-org/rez-next/issues/383)) ([55ddc5c](https://github.com/vx-org/rez-next/commit/55ddc5ccd244cc407cafcbe3fb0f1873e921d579))
* **config:** reject malformed env overrides and merge cache overrides ([#378](https://github.com/vx-org/rez-next/issues/378)) ([9905452](https://github.com/vx-org/rez-next/commit/9905452e8d003930e929923bbbeac42db06dec6b))
* **deps:** update quinn-proto to 0.11.18 for security advisories ([#386](https://github.com/vx-org/rez-next/issues/386)) ([9439804](https://github.com/vx-org/rez-next/commit/9439804cb785280f1dd2b109cdee4323d32a7e1e))


### ⚙️ Configuration

* surface upstream settings that the Rust binary silently dropped ([#377](https://github.com/vx-org/rez-next/issues/377)) ([bb7b9fe](https://github.com/vx-org/rez-next/commit/bb7b9fefa985e136505eb28e7ba495fcbb60d31c))

## [0.3.11](https://github.com/vx-org/rez-next/compare/v0.3.10...v0.3.11) (2026-10-12)


### 🐛 Bug Fixes

* **bench:** isolate Criterion identities and reject duplicate results ([d3289a4](https://github.com/vx-org/rez-next/commit/d3289a425d94bc40b45e340089adab748f8b76f5))
* **build:** prevent script-mode side effects and recursive staging copies ([8215605](https://github.com/vx-org/rez-next/commit/82156050818a8b35e1f3f5c54fc40e17ece7c985))
* **config:** align native loader environment precedence ([3629d67](https://github.com/vx-org/rez-next/commit/3629d673fd58a04aac599583b856fea3aefdca71))
* **config:** apply layered config files and define keys in one registry ([56c0bfb](https://github.com/vx-org/rez-next/commit/56c0bfb8fd9920b8b9ff5e14455e57aea96acce7))
* **config:** prefer plain Rez environment overrides over JSON ([5e17de1](https://github.com/vx-org/rez-next/commit/5e17de1a2ac0330632194985e0a6855c29fad041))
* **python:** load configuration values and reject partial resolved contexts ([f03716f](https://github.com/vx-org/rez-next/commit/f03716f36387324c6095ab11ab0bbc3d9addf300))

## [0.3.10](https://github.com/loonghao/rez-next/compare/v0.3.9...v0.3.10) (2026-10-09)


### 🚀 Features

* expose strict runtime SDK for package consumers ([#307](https://github.com/loonghao/rez-next/issues/307)) ([e500ac9](https://github.com/loonghao/rez-next/commit/e500ac92abf5199c0df0fb959323a8249d80500d))


### 🐛 Bug Fixes

* preserve canonical package layouts and command environments ([#311](https://github.com/loonghao/rez-next/issues/311)) ([1d53d7a](https://github.com/loonghao/rez-next/commit/1d53d7ab53ea91b93f71cfa47b7017ac5b88022d))

## [0.3.9](https://github.com/loonghao/rez-next/compare/v0.3.8...v0.3.9) (2026-10-06)


### 🚀 Features

* **vx:** expose the release workflow as a vx extension ([d551da3](https://github.com/loonghao/rez-next/commit/d551da31f016eb88abf437e0460cf67b5ebb83ba))


### 🐛 Bug Fixes

* **deps:** update rust crate base64 to 0.23 ([#252](https://github.com/loonghao/rez-next/issues/252)) ([f612e94](https://github.com/loonghao/rez-next/commit/f612e945e710e7dba224e51cc712cf52b59abd8e))
* **deps:** update rust crate dirs to v7 ([#294](https://github.com/loonghao/rez-next/issues/294)) ([1eff7f5](https://github.com/loonghao/rez-next/commit/1eff7f51e3b3c440b8f788ba35cf22a6b7751149))
* **release:** create the VCS tag only after a successful release ([fa39b56](https://github.com/loonghao/rez-next/commit/fa39b56e75485efc98ef4ec82afa52d11f42ec95))
* **release:** keep an existing tag instead of failing to re-create it ([b7a5ca9](https://github.com/loonghao/rez-next/commit/b7a5ca95c49134878a732ca84249d926d6e6122a))
* **vx:** refuse to re-release an existing version ([b2d639c](https://github.com/loonghao/rez-next/commit/b2d639c6965c35aa37dc5976356b4f07d9590443))
* **vx:** stop --dry-run from silently becoming a real release ([196dc95](https://github.com/loonghao/rez-next/commit/196dc9567b6791ee59dc29e3617f0242d57a99e8))

## [0.3.8](https://github.com/loonghao/rez-next/compare/v0.3.7...v0.3.8) (2026-09-25)


### 🐛 Bug Fixes

* **build:** vendor build_plugins.py so rez-next-build can be packaged ([ec07958](https://github.com/loonghao/rez-next/commit/ec07958ed7871131c6829a51b7fb211e8a5a580b))
* **build:** vendor build_plugins.py so rez-next-build can be published to crates.io ([a88317d](https://github.com/loonghao/rez-next/commit/a88317dfca1d5df8e54f25d7af2ecd94cc62f84b))

## [0.3.7](https://github.com/loonghao/rez-next/compare/v0.3.6...v0.3.7) (2026-09-24)


### 📚 Documentation

* **api-stability:** define public API contract and gate it in CI ([5880a47](https://github.com/loonghao/rez-next/commit/5880a47f2eb5486479663dc9f4ed73274105f8f2))
* **api-stability:** resolve stable-surface/exclusion overlap ([#274](https://github.com/loonghao/rez-next/issues/274)) ([000ac45](https://github.com/loonghao/rez-next/commit/000ac45e81e52cb9af14affd45bc40b61d4aa0af))
* define the public API stability contract, gate it in CI, and fix PyVersion drift ([1a787a1](https://github.com/loonghao/rez-next/commit/1a787a1d3c314a0438b8ffc9e6a4eab5be6bd681))
* define the public API stability contract, gate it in CI, and fix PyVersion drift ([#271](https://github.com/loonghao/rez-next/issues/271)) ([1a787a1](https://github.com/loonghao/rez-next/commit/1a787a1d3c314a0438b8ffc9e6a4eab5be6bd681))
* fix PyVersion/PyVersionRange drift in Python examples ([ba20b32](https://github.com/loonghao/rez-next/commit/ba20b321d7aac086d5a791d216e80554d46e9753))

## [0.3.6](https://github.com/loonghao/rez-next/compare/v0.3.5...v0.3.6) (2026-07-16)


### 🐛 Bug Fixes

* align release targets and Python support ([dd3fe81](https://github.com/loonghao/rez-next/commit/dd3fe814926a1c2591836c1373f84ef118242913))
* isolate security audit toolchain ([f82e633](https://github.com/loonghao/rez-next/commit/f82e63356d0941027596badfa5ec1c032f97affb))

## [0.3.5](https://github.com/loonghao/rez-next/compare/v0.3.4...v0.3.5) (2026-07-15)


### 🚀 Features

* add live build events and plugins ([09fdc2c](https://github.com/loonghao/rez-next/commit/09fdc2ce65fc57bd276fe1f110fa3b995c31e564))
* align Rez CLI and Python APIs ([5928fe5](https://github.com/loonghao/rez-next/commit/5928fe51f31fe6a60cc82dc2ba2e0f6a0c2ddd25))
* harden production release contracts ([ab1dbc1](https://github.com/loonghao/rez-next/commit/ab1dbc1b90a4690681cfff596e7270ee34bc9729))


### 🐛 Bug Fixes

* activate rez environments through shell scripts ([4f829bb](https://github.com/loonghao/rez-next/commit/4f829bbc329b73453b112a19c47adc42dafb8b36))
* align inplace test semantics ([541fcc5](https://github.com/loonghao/rez-next/commit/541fcc5544f81c1aeb091824d1edb2fda7b51928))
* avoid cache stats deadlock ([63429a4](https://github.com/loonghao/rez-next/commit/63429a438add6347fc420602470ec4f59e334601))
* **ci:** ensure x86_64-pc-windows-gnu target installed for active toolchain ([db63a91](https://github.com/loonghao/rez-next/commit/db63a9167f678186390a1191ff8dff29e892079b))
* **deps:** update rust crate pyo3 to 0.29 ([#203](https://github.com/loonghao/rez-next/issues/203)) ([0401e25](https://github.com/loonghao/rez-next/commit/0401e25a716392cbcf354d9e65c0d9b277c4a309))
* **deps:** update rust crate zip to v8 ([#181](https://github.com/loonghao/rez-next/issues/181)) ([f2cb221](https://github.com/loonghao/rez-next/commit/f2cb221cce7546e869803a1b0dc7f2c42f0960e5))
* enforce variant build and test contracts ([76bc8c9](https://github.com/loonghao/rez-next/commit/76bc8c9b51f88f5c5633cec74d42360271961034))
* execute package aliases in rez env ([241861b](https://github.com/loonghao/rez-next/commit/241861b9733f904bdb18d784be0f9fd165e830b8))
* harden builds and Windows validation ([7120100](https://github.com/loonghao/rez-next/commit/71201001e320a1a3f605675b79fc752ec4e2cc69))
* harden cross-platform build validation ([f562ae7](https://github.com/loonghao/rez-next/commit/f562ae7c82d644b1a62c99a1aadc0c7cd72fc1d3))
* parse grouped benchmark results ([830982d](https://github.com/loonghao/rez-next/commit/830982d186f43924658b4c76edde6f096b1649a7))
* preserve benchmark result publishing ([47fe0ed](https://github.com/loonghao/rez-next/commit/47fe0edf3f7906a10acf88ea6b12b12bb1750b2d))
* preserve plugin archive permissions ([af225ff](https://github.com/loonghao/rez-next/commit/af225ff1ea594081edc0e0df5ea7e26ebc0a5a8b))
* preserve Unix runtime contracts ([5010eae](https://github.com/loonghao/rez-next/commit/5010eaea7f95a84ddd2e196838c0bf824b25bfc8))
* reject unsupported package definitions ([ea7d78f](https://github.com/loonghao/rez-next/commit/ea7d78fb4c5becce5c05a1b73c7786b836f1f96c))
* repair release version synchronization ([01df2b3](https://github.com/loonghao/rez-next/commit/01df2b3ebbd85f1297fd07e50bfbcbb3478ce7c0))
* report Unix symlink creation errors ([59faa04](https://github.com/loonghao/rez-next/commit/59faa04cc5cd2b2ded0d4802592c5ffe3d65c70b))
* respect POSIX shell detection ([9550481](https://github.com/loonghao/rez-next/commit/955048133dac3bd4b7d6a736302ff5b002749c36))
* support Cargo workspace releases ([900496d](https://github.com/loonghao/rez-next/commit/900496d8defc59b1c563e7125d30437e0d6cfa3a))
* support Python 3.9 annotations ([0a501d7](https://github.com/loonghao/rez-next/commit/0a501d70453d07c8669ee856d221cd2f4da860cc))
* support standard rez build env vars ([9f3c54a](https://github.com/loonghao/rez-next/commit/9f3c54a518a299223e796941d3db60a39b7d7f1e))
* support workspace release automation ([eae067a](https://github.com/loonghao/rez-next/commit/eae067a056e36f80708f85c5b72fb52d937be377))
* update python build bindings ([ca5c295](https://github.com/loonghao/rez-next/commit/ca5c295ec42e121774c7c8295043cb77e1c19b6f))
* update vulnerable transitive dependencies ([30c9b87](https://github.com/loonghao/rez-next/commit/30c9b872e2826ea3319aa8e777114899060e7538))


### 📚 Documentation

* add llms.txt/llms-full.txt, update AGENTS.md/CLAUDE.md/GEMINI.md with corrected crate count, version, and module references ([#185](https://github.com/loonghao/rez-next/issues/185)) ([494f6c3](https://github.com/loonghao/rez-next/commit/494f6c3fc00b41e16885275dd8276666454c4b1e))
* comprehensive doc refresh - add 19 missing modules, fix counts ([bfcfcef](https://github.com/loonghao/rez-next/commit/bfcfcef741915bd5da2fc9d2da8f577bd6f94864))
* comprehensive doc refresh - fix submodule counts, add missing modules, improve disclosure chain ([a893379](https://github.com/loonghao/rez-next/commit/a8933799a3fef10d040e7d1ec1d3c5c1ff59b141))
* fix module count from 41 to 40 across all docs (Run [#4](https://github.com/loonghao/rez-next/issues/4)) ([b42ec33](https://github.com/loonghao/rez-next/commit/b42ec33cd2d601000e8ba38eae2abaf604d28a2c))
* fix module counts - remove 30 non-existent modules from all tables ([637ab87](https://github.com/loonghao/rez-next/commit/637ab87835cc182bc905c418e8cc2edae1f1b9a5))
* fix module counts and remove non-existent modules from all tables ([#190](https://github.com/loonghao/rez-next/issues/190)) ([637ab87](https://github.com/loonghao/rez-next/commit/637ab87835cc182bc905c418e8cc2edae1f1b9a5))
* fix module counts and remove non-existent modules from tables ([bbdb14d](https://github.com/loonghao/rez-next/commit/bbdb14d3b64a1d5298509483349383d5bca736ae))
* fix outdated module/test counts and add CLI info (Run [#3](https://github.com/loonghao/rez-next/issues/3)) ([1b7776a](https://github.com/loonghao/rez-next/commit/1b7776afc1f5b31f7be9e6eaab0837e61d3f823e))
* update documentation to reflect current project state (20 crates, 58 submodules) ([aec5918](https://github.com/loonghao/rez-next/commit/aec5918ae392a9580c7b820c1a846a03761aa9a7))


### ♻️ Refactoring

* remove legacy Rez utils mirror ([7907a17](https://github.com/loonghao/rez-next/commit/7907a17264b015d116e2b2b13db00b5ab64c13b0))
* remove legacy YAML package support ([2bb3832](https://github.com/loonghao/rez-next/commit/2bb3832ec308f81668a8755e8ea63c37754e7024))
* simplify package test discovery ([670c287](https://github.com/loonghao/rez-next/commit/670c2875c5ce6d2710ae033b7ece5213d54ce4ef))

## [0.3.4](https://github.com/loonghao/rez-next/compare/v0.3.3...v0.3.4) (2026-05-18)


### 🐛 Bug Fixes

* set rez build source path env ([c396c40](https://github.com/loonghao/rez-next/commit/c396c4088cc5e535f3f9993eb48c7be0cf627a0e))

## [0.3.3](https://github.com/loonghao/rez-next/compare/v0.3.2...v0.3.3) (2026-05-17)


### 🐛 Bug Fixes

* stabilize release ci checks ([67f7185](https://github.com/loonghao/rez-next/commit/67f718537565a91c47098a3e34be25fa586a8bfb))

## [0.3.2](https://github.com/loonghao/rez-next/compare/v0.3.1...v0.3.2) (2026-05-17)


### 🚀 Features

* **core:** expose package metadata constants ([eee9964](https://github.com/loonghao/rez-next/commit/eee99641ab53922a55d307279d87eb40b661dbc6))
* **deprecations:** add RezDeprecationWarning and warn helper ([7ca7669](https://github.com/loonghao/rez-next/commit/7ca76692e3bcbdf5309acef2c13097912d58b403))
* **deprecations:** expose deprecation bindings ([dd46dd5](https://github.com/loonghao/rez-next/commit/dd46dd5c10e464b287bfcab72322f8050e7387be))
* merge auto-improve branch ([22c9ba8](https://github.com/loonghao/rez-next/commit/22c9ba8954265f1c0efe70352e9d98fbe9e07539))
* **package_cache:** add cache capacity helpers ([3ea2d48](https://github.com/loonghao/rez-next/commit/3ea2d485fda92a74adb2e6476c0c5833260f71c9))
* **package_cache:** add PackageCache and VariantHandle ([3cc2471](https://github.com/loonghao/rez-next/commit/3cc2471184ff7d9d34d2ebc48550d4aa1a5cc335))
* **package_order:** add package order bindings ([e63e2d4](https://github.com/loonghao/rez-next/commit/e63e2d42bb08f601e8cd53f7fbb4d94212d8b519))
* **package_py_utils:** add requirement expansion helpers ([bf3a552](https://github.com/loonghao/rez-next/commit/bf3a5529bd58b2ff1734f58b1fba5057e7234603))
* **package_remove:** expose package removal bindings ([0c9bdb2](https://github.com/loonghao/rez-next/commit/0c9bdb265078bf61b937e2dcb2739cd65d4460ff))
* **package_resources:** expose package resources bindings ([18ee330](https://github.com/loonghao/rez-next/commit/18ee330552ad15f7c61a34b4b8098d8b9fc44d38))
* **package_search:** expose package search bindings ([8988743](https://github.com/loonghao/rez-next/commit/898874356f2c8d2fc6430566e367d1510278344b))
* **package:** add DeveloperPackage path support ([fb66233](https://github.com/loonghao/rez-next/commit/fb662332c32fb5a814d988c1ff879f40683bf79d))
* **package:** add package serialization helpers and mutators ([26a2e93](https://github.com/loonghao/rez-next/commit/26a2e9357759abdb4c739772014eb4565ee38307))
* **python:** add command module Python bindings (Cycle 328) ([3f154a0](https://github.com/loonghao/rez-next/commit/3f154a0874b84d3a287ea758a13075f38187ac65))
* **python:** add py_read_package_data() binding to serialise module ([8a9e0ab](https://github.com/loonghao/rez-next/commit/8a9e0ab2496714d06bbbbcaef18c0f6988726bc8))
* **python:** enhance test module with PackageTestRunner and PackageTestResults ([99eb614](https://github.com/loonghao/rez-next/commit/99eb614b1a70994bf5729fc4e30f298b61865df6))
* **release-hook:** add EmailHook and WebHook built-in implementations (Cycle 303) ([7d2560e](https://github.com/loonghao/rez-next/commit/7d2560e7a9d968e2f8e8b97fe5adbf447f6c1f34))
* **serialise:** add read_package_data() function to deserialise from file ([340c55f](https://github.com/loonghao/rez-next/commit/340c55f524378a2ec2764caf0cd910ea9d07cfae))
* **serialise:** align package serialisation with Rez ([1b08046](https://github.com/loonghao/rez-next/commit/1b080469b863e08155c0b533758e49adb145de7f))
* **types:** mark package as typed ([5f0c714](https://github.com/loonghao/rez-next/commit/5f0c7149ba0552835ac1e1ba9a7e726815eb8e3c))
* **util:** add command module with execute_command and tests (Cycle 328) ([a52084c](https://github.com/loonghao/rez-next/commit/a52084c0e925dbf673dad60a1658fb43a1f8c390))
* **util:** expose base26 helpers ([cbc29fb](https://github.com/loonghao/rez-next/commit/cbc29fb6c276d557fe46325e5d1e9e527ab0ec22))
* **util:** expose system helpers ([3aebf60](https://github.com/loonghao/rez-next/commit/3aebf6036357b58560c3bda3016ed329106d64bc))
* **utils:** add filesystem utilities and Python bindings (Cycle 304) ([c7595ac](https://github.com/loonghao/rez-next/commit/c7595ace1034ed27c0fb21950fb5e0af8e1fa491))
* **vcs:** add VCS release bindings ([1ad9362](https://github.com/loonghao/rez-next/commit/1ad936266a301af6e6002874b2a27996ac45ec9d))


### 🐛 Bug Fixes

* **ci:** correct maturin build and add comprehensive e2e tests ([#140](https://github.com/loonghao/rez-next/issues/140)) ([6e91278](https://github.com/loonghao/rez-next/commit/6e9127871763b7bdfca6de8703ed57e7a1846eea))
* **ci:** stabilize cross-platform test compatibility ([e5bcbca](https://github.com/loonghao/rez-next/commit/e5bcbcaa2890e539a4e93ae638696eca4516b60e))
* **ci:** support python 3.9 and platform paths ([2b8ef02](https://github.com/loonghao/rez-next/commit/2b8ef025acfcdcfcb580b6ecf4a00d24b30dd681))
* **exceptions:** align exception classes with Rez ([d1a7b35](https://github.com/loonghao/rez-next/commit/d1a7b35c67e92eafa3c811adb7d2b92e083ee2e7))
* **exceptions:** import native exception bindings ([ecf1101](https://github.com/loonghao/rez-next/commit/ecf11015da4e37df8aa38843b684150bd5855b9b))
* **init:** load native module and add module entrypoint ([983e9d4](https://github.com/loonghao/rez-next/commit/983e9d40fd4865e66c2dccf584ea2883162b55f6))
* **package_search:** terminate reverse dependency traversal ([99302e5](https://github.com/loonghao/rez-next/commit/99302e584f6fe3a47792dcc6a8191d135247fac1))
* **package:** include missing fields in package.py output ([e38953f](https://github.com/loonghao/rez-next/commit/e38953fb2a623f3bd672e036ab639c92024bf85a))
* **python:** fix import rez_next and complete module (Cycle 244) ([#141](https://github.com/loonghao/rez-next/issues/141)) ([39da1c0](https://github.com/loonghao/rez-next/commit/39da1c01e6f028b295604d2f1888201989014836))
* **repository:** count versioned package stats ([c28ed99](https://github.com/loonghao/rez-next/commit/c28ed9958dc4f088a3bfeaffd0dda28c487a3f57))
* **serialise:** fix typo and add Python tests for serialise_ module (Cycle 302) ([4929df7](https://github.com/loonghao/rez-next/commit/4929df7b2970a21878abe3d1d8481bebbbc20541))
* **util:** gate Windows-only test import ([21f27de](https://github.com/loonghao/rez-next/commit/21f27dedc8e8d591cc3d85b61952baa1a2b1b6a7))


### 📚 Documentation

* add AI agent documentation (AGENTS.md, llms.txt, etc.) ([3daf193](https://github.com/loonghao/rez-next/commit/3daf1932340d184ce0e3c324fc4d35dadb738398))
* **readme:** mark project as experimental Rust rewrite ([5afcc2e](https://github.com/loonghao/rez-next/commit/5afcc2eca5003f0ef50840dff03bbc96847d4860))

## [0.3.1](https://github.com/loonghao/rez-next/compare/v0.3.0...v0.3.1) (2026-04-29)


### 🚀 Features

* add 22 new rez compat tests and fix Python bindings (set_version, version_range) ([6e615c6](https://github.com/loonghao/rez-next/commit/6e615c611cdb88442ef98ac48b4429eca611651d))
* Add comprehensive CI/CD configuration ([9ad9ac8](https://github.com/loonghao/rez-next/commit/9ad9ac81334cd67f4f6b4c7b09684072546057e1))
* add cross-platform release pipeline with install scripts ([#51](https://github.com/loonghao/rez-next/issues/51)) ([d18d81f](https://github.com/loonghao/rez-next/commit/d18d81fded479e00bee42585a00db14d5e8b236e))
* add experimental warning and clean up unnecessary files ([0d081c7](https://github.com/loonghao/rez-next/commit/0d081c76b7f358c0b348b3458be9faca713feb49))
* add flamegraph performance profiling support ([f9ad778](https://github.com/loonghao/rez-next/commit/f9ad778cddf8822927d09387a886f980d1039e7c))
* add self-update command and update README with badges and install instructions ([#117](https://github.com/loonghao/rez-next/issues/117)) ([a967b93](https://github.com/loonghao/rez-next/commit/a967b93b525cfe7a87e1d7e091bcff8f5ecc0b55))
* **bench,test:** add cache_operations_benchmark (7 benches) + 5 solver edge-case tests [iteration-done] ([0c8a5e1](https://github.com/loonghao/rez-next/commit/0c8a5e124dc11bd51b4e8c46a244f41c7377f790))
* **bench:** add solver_bench_v2 using DependencyResolver API, rex_benchmark (rex parse/execute perf) ([a19a7ef](https://github.com/loonghao/rez-next/commit/a19a7efd004b3e8324af26a2dedaf7e74987b9a7))
* **bench:** add solver_real_repo_bench with DCC pipeline scenarios ([9c561e5](https://github.com/loonghao/rez-next/commit/9c561e5f07bef47c4999ecdc68595aa64ce3fcba))
* **bench:** automated performance comparison vs rez Python ([4e027ef](https://github.com/loonghao/rez-next/commit/4e027efe1ddaa51f0355f520fbeb429f06390890))
* **cli,tests:** implement 4 TODOs + tests + fix py bad patterns [iteration-done] ([f85388c](https://github.com/loonghao/rez-next/commit/f85388c571d683124d6b3de800e6a557a5e531c9))
* **compat:** add 5 new rez compat tests, unify version constraint semantics ([7647c45](https://github.com/loonghao/rez-next/commit/7647c45062f9aff44f08bc495ecb725b24e56aca))
* **compat:** add advanced solver tests, extend rez_compat tests, add Python bundles/cli/utils modules ([2b89d59](https://github.com/loonghao/rez-next/commit/2b89d59ba59d92ec18e2494eb560db204c9198cc))
* **compat:** add real repo E2E integration tests, fix rez version constraint semantics ([0db59a7](https://github.com/loonghao/rez-next/commit/0db59a75648b5adb928f018e56b7391ebe450646))
* **compat:** enhance package.py def commands() Rex DSL parsing, add Python context bindings API, add rez compat integration tests ([5c97f4c](https://github.com/loonghao/rez-next/commit/5c97f4cbb98b30c90d5a99ba974c4263df882712))
* complete package.py parsing and prepare for crate.io release ([2c7678f](https://github.com/loonghao/rez-next/commit/2c7678f38b6bb243eba3e9c9c7552f25f80043b1))
* comprehensive Rez core implementation with tests and honest documentation ([8095f04](https://github.com/loonghao/rez-next/commit/8095f0476cd445e7217d30b7297f144c44245510))
* comprehensive Rez core implementation with tests and honest documentation ([63a6f0f](https://github.com/loonghao/rez-next/commit/63a6f0f796b42c4aa1d7d08808a56e0a982030ae))
* comprehensive Rez core implementation with tests and honest documentation ([e7203b9](https://github.com/loonghao/rez-next/commit/e7203b9f90523d9c29d59b9bc544e4b872f23d9e))
* comprehensive Rez Python API with 308 compatibility tests ([95cdae7](https://github.com/loonghao/rez-next/commit/95cdae7e8f1cd1243a9d8b7ff9fa55e818855690))
* **deps:** upgrade dependencies + Python 3.7 CI + E2E tests + auto-improve Cycles 70-90 ([0aa7024](https://github.com/loonghao/rez-next/commit/0aa70242ee844d17791255dd323c8466a9405ba7))
* enable rez.exe executable build without Python dependencies ([1f539d5](https://github.com/loonghao/rez-next/commit/1f539d54dd372e9f0fc308013c7a7dd6ec70286f))
* **env,packages:** add rez.env submodule (RezEnv/PackageFamily/get_activation_script), rez.packages submodule; 4 env_bindings tests + 12 Python API tests for env/packages/plugins ([ebaa50e](https://github.com/loonghao/rez-next/commit/ebaa50e8437b31b84a0cc28ecb406add0b274e62))
* **forward,release:** add rez.forward + rez.release submodules; 20 new compat tests for context serialization, forward scripts, release flow, version semantics ([0b45799](https://github.com/loonghao/rez-next/commit/0b45799f2cedbc7fbfaaa410dc275010979edd6e))
* implement comprehensive testing framework with ABI3 support ([cc5fa24](https://github.com/loonghao/rez-next/commit/cc5fa24321b4d367d2622a4b0781c43b840a8062))
* Initialize rez-core Rust project with MVP structure ([778ae5d](https://github.com/loonghao/rez-next/commit/778ae5dea4f1b79eab71798eba3f78c17ff1efa2))
* **logging:** Cycle 35 — replace eprintln! with tracing::warn! in library code [iteration-done] ([5f96bac](https://github.com/loonghao/rez-next/commit/5f96bac806e886a70d7449899877bf77d33a2221))
* migrate to release-please and justfile (aligned with clawup) ([#62](https://github.com/loonghao/rez-next/issues/62)) ([afec281](https://github.com/loonghao/rez-next/commit/afec28182ba68a3fed5475968467530b54815399))
* **package:** add commands_function field to Package struct; +16 compat tests (commands_function/context-activation/solver-weak/serializer-commands); 308 total [iteration-done] ([e3a50a9](https://github.com/loonghao/rez-next/commit/e3a50a991ffa944cb07f268913f81d7ebc4ebbe4))
* **package:** add conflict requirement support (!pkg) with parse, to_string, and unit tests [iteration-done] ([e8c853d](https://github.com/loonghao/rez-next/commit/e8c853d048f952332cc2a99b52f643e6d688c298))
* **package:** add Package::is_valid() method; +16 compat tests (is_valid/validate/version-range/rex-dsl); 292 total [iteration-done] ([21d7a06](https://github.com/loonghao/rez-next/commit/21d7a06e5b29e4c200928e433deedbd0f27f1f57))
* **pip:** add rez.pip submodule, pip-to-rez conversion API, 11 pip compat tests, pip_conversion_benchmark; fix unused import warnings in python bindings ([32ab9f8](https://github.com/loonghao/rez-next/commit/32ab9f81c45501d1d0b0e7d872dc696cd25c1d24))
* **pkg_cache,tests:** implement daemon polling loop + 11 new tests [iteration-done] ([4d4fd28](https://github.com/loonghao/rez-next/commit/4d4fd285fcb0044c375dc716c9f91d3de5ce5949))
* **plugins:** add rez.plugins submodule with RezPluginManager, Plugin classes; register builtin shell/build_system/release_hook plugins; 8 plugin tests + 11 Python API tests ([e12977f](https://github.com/loonghao/rez-next/commit/e12977f08374b19210b1a8380e6fafac658f2914))
* **python:** add mixed Rust/Python layout with stub submodules for proper import support ([2227cc4](https://github.com/loonghao/rez-next/commit/2227cc4da1508391e603d247f0ee2155507c8961))
* **python:** add PyVersionRange.any()/none() classmethods, from_str()/as_str() + conflict/weak requirement Rust & Python tests [iteration-done] ([a35922f](https://github.com/loonghao/rez-next/commit/a35922fea943307c313906c4e4c5b099546c460b))
* **python:** expand selftest to 15 rez compat checks covering version/rex/shell/suite/repo ([9657d17](https://github.com/loonghao/rez-next/commit/9657d17d92446ebf2e6aec2d0e428814bfbdd25d))
* **release:** squash merge auto-improve into v0.3.0 ([15df936](https://github.com/loonghao/rez-next/commit/15df9369f084309f1b742d9c5a1219d77d3b939c))
* rename project from rez-core to rez-next and add Python integration docs ([cd34c15](https://github.com/loonghao/rez-next/commit/cd34c153cc2ee285b6abf2699346f3afd9d7fcf1))
* **repository:** Cycle 63 — support package.py in FileSystemRepository + variants tests + split filesystem tests [iteration-done] ([a70d978](https://github.com/loonghao/rez-next/commit/a70d97858461d9be10b5b7b45c3e04f3f75162b7))
* **rex+tests:** add comment() DSL support in parser; +18 compat tests (phases 115-120: VersionRange ops/DependencyGraph/Rex DSL/Repository scan/DependencyConflict); 349 total [iteration-done] ([ac91ec1](https://github.com/loonghao/rez-next/commit/ac91ec13d875be587835730fb0a6c9ace39e8406))
* **rex+tests:** add comment() fn tests in parser.rs; +17 compat tests (phases 121-125: Suite/Rex executor/Package/Version); 366 total [iteration-done] ([b2f4f77](https://github.com/loonghao/rez-next/commit/b2f4f77620a75122f6503afda1ca8155944e512a))
* **rex:** add resetenv/info/error/stop DSL support, rex benchmark, 10 new tests (80 total) ([92e5aa6](https://github.com/loonghao/rez-next/commit/92e5aa64f7a7d17209788bb16e409b41a8177eb6))
* setup crate publishing with release-plz automation ([d0751a5](https://github.com/loonghao/rez-next/commit/d0751a520097ab37f2077d6371d49b90b407cc59))
* setup Python bindings configuration ([eebe3e6](https://github.com/loonghao/rez-next/commit/eebe3e69a4f623cfe637b79a8385734cb48997f5))
* simplify CI/CD configuration following pydantic-core best practices ([c780b44](https://github.com/loonghao/rez-next/commit/c780b44bdd55e7c368ab28cefc7a02bee21f7bd8))
* **solver,search,package:** implement TODO items — version preference heuristic, pretty YAML, relative time filters [iteration-done] ([95d4c9b](https://github.com/loonghao/rez-next/commit/95d4c9bb602f2814bc893a1d24fd98258be5b05c))
* **solver:** add strict_mode to SolverConfig + 5 strict mode tests [iteration-done] ([ec0b6bf](https://github.com/loonghao/rez-next/commit/ec0b6bf29c7c38a3d590f29c7eaa06e72bfaad95))
* **solver:** allow_prerelease filter + --strict CLI flag + 10 advanced tests [iteration-done] ([89b39a3](https://github.com/loonghao/rez-next/commit/89b39a3447fc0ed344e89211cfc0d96a49c0f3f8))
* **solver:** enable A* search module with real types, fix repository TODO items and CLI build variant selection ([620e93f](https://github.com/loonghao/rez-next/commit/620e93f1964e4f5d1bf0397d03c02c3d95d084ae))
* **solver:** implement PackageRequirement compatibility check via VersionRange intersection ([f8bc9c8](https://github.com/loonghao/rez-next/commit/f8bc9c8ceae2db25c92a7bf30b13f263004dc3c5))
* squash merge auto-improve (Cycle 64-68) — solver/context/build tests, bind/repo refactors, Python binding improvements, fmt fixes ([fa4cbd3](https://github.com/loonghao/rez-next/commit/fa4cbd3424de013b31568c504a542baadec48c07))
* squash merge auto-improve branch - solver tests, benchmarks, cleanup ([8eb4d28](https://github.com/loonghao/rez-next/commit/8eb4d28b4cd400e252a15abd07507b608655e9c1))
* **test:** add CLI e2e tests for rez-next binary ([b52b63f](https://github.com/loonghao/rez-next/commit/b52b63fc5838af5873ffcff1f40f46ac745809e6))
* **tests:** +11 internal unit tests (cache: clear/type/stats/hitrate +5; solver: heuristics admissibility/scenario/depth +6) [iteration-done] ([bb68087](https://github.com/loonghao/rez-next/commit/bb68087d5e8ab4ee107a1f468b3a94f2e8dc73df))
* **tests:** +18 compat tests (phases 126-130: Cache/MultiLevelEntry/EnvManager/AStarSolver); 384 total [iteration-done] ([40dfc9e](https://github.com/loonghao/rez-next/commit/40dfc9eccbecdc849620b1e175548f6c66e6da7b))
* **tests:** +18 compat tests (phases 136-140: Rex info msgs/EnvironmentSpec/ResolutionSummary/DependencyGraph constraints/ShellType); 424 total [iteration-done] ([97186aa](https://github.com/loonghao/rez-next/commit/97186aa44c464fed06265c2071265768dcdd6269))
* **tests:** +22 compat tests (phases 131-135: SearchState path/validity/goal/ResolutionResult/RepoCacheConfig/RepoMetadata); +6 graph internal unit tests; 406 total [iteration-done] ([a6394f5](https://github.com/loonghao/rez-next/commit/a6394f5ac9a08039068e077c1cbead00196c683d))
* **tests+package:** add 12 new compat tests (phases 136-143), fix PackageRequirement::parse weak prefix [iteration-done] ([5d41943](https://github.com/loonghao/rez-next/commit/5d419439a02c34b68779574b09928bb3eb6ba659))
* **todos:** implement 7 TODO items — fish completions, terminal size, SHA256 checksum, eviction/hit/alloc metrics, time-based rm, io/parsing time tracking, LRU eviction [iteration-done] ([368b5bc](https://github.com/loonghao/rez-next/commit/368b5bcca7c69ee65e640641b84941c93b38d600))
* **version,python:** add VersionRange::any()/none() constructors and PyPackageRequirement.conflict getter [iteration-done] ([d6f9adf](https://github.com/loonghao/rez-next/commit/d6f9adf8c6d619694b2708f43203f541375d3c65))
* **version:** improve token comparison + 6 prerelease ordering tests (Cycle 29) [iteration-done] ([d902406](https://github.com/loonghao/rez-next/commit/d90240662cd2097c7daa482ddcf95f920c681497))


### 🐛 Bug Fixes

* Fix:  ([49ad6c5](https://github.com/loonghao/rez-next/commit/49ad6c5ae3230d73b26b99d511bb1567185c5fd8))
* add version numbers to internal dependencies and resolve package compilation issues ([2581b2d](https://github.com/loonghao/rez-next/commit/2581b2d89198b8b2a188dd4283c6222af7847b55))
* **bench:** add CRITERION_QUICK mode to prevent CI timeout ([a20f1c7](https://github.com/loonghao/rez-next/commit/a20f1c7680b99a5b9cb820c7cdc7d4658472481f))
* CI compilation errors and release workflow alignment with clawup ([#58](https://github.com/loonghao/rez-next/issues/58)) ([78b578e](https://github.com/loonghao/rez-next/commit/78b578e93bcb78eb044e19e706842b44be58867c))
* **ci:** drop --release from maturin develop to avoid --include-debuginfo/--strip conflict ([da8442e](https://github.com/loonghao/rez-next/commit/da8442e1d4c8844cf1ad3bbd0e419ee7840c80fb))
* **ci:** eliminate duplicate release runs and enable PyPI wheel publishing ([49ad6c5](https://github.com/loonghao/rez-next/commit/49ad6c5ae3230d73b26b99d511bb1567185c5fd8))
* **ci:** publish Python wheels to PyPI from release workflow ([35fafa6](https://github.com/loonghao/rez-next/commit/35fafa6023433e392cff91243dffdcdaa9d06000))
* **ci:** remove global strip=true from pyproject.toml to fix maturin develop abi3 conflict ([28c2694](https://github.com/loonghao/rez-next/commit/28c269463d50a1547b718a97167f8dc7c30cc151))
* **ci:** resolve win-msvc test race, security audit permissions, and yanked dep ([#113](https://github.com/loonghao/rez-next/issues/113)) ([9ba145b](https://github.com/loonghao/rez-next/commit/9ba145b7134a5abdf7bee2a4aa494fd932b8b818))
* **ci:** rustfmt format all files and regenerate Cargo.lock to fix checksum mismatch ([05f6492](https://github.com/loonghao/rez-next/commit/05f6492dbde81a2cf2a9da520c1c05f1d235b3bf))
* **ci:** squash auto-improve branch + fix duplicate release pipeline ([d1045c0](https://github.com/loonghao/rez-next/commit/d1045c0ac49dd8bb04fc983e0afa5338fd0661e9))
* **cli:** fix all 5 e2e test failures: bundle path, search JSON, plugins no-arg, test dedup [iteration-done] ([0e1d1a1](https://github.com/loonghao/rez-next/commit/0e1d1a1906f0bfb1f7d6bc4474ad9c8f57f55cf0))
* **deps:** Cycle 79 — fix Windows path separator bug, pyo3/bincode/whoami v2 migration, list_bound_packages_in contract tests [iteration-done] ([5304bc9](https://github.com/loonghao/rez-next/commit/5304bc9c77e5f95fe3cf7887f661f41887000332))
* **deps:** update rust crate base64 to 0.22 ([#74](https://github.com/loonghao/rez-next/issues/74)) ([d5fec05](https://github.com/loonghao/rez-next/commit/d5fec050a79f03ceb275379c90c941a29d8fcb52))
* **deps:** update rust crate bincode to v3 ([f360f7d](https://github.com/loonghao/rez-next/commit/f360f7d169c07def4f05626df3121a15c7f4a312))
* **deps:** update rust crate pyo3 to 0.28 ([861bbe3](https://github.com/loonghao/rez-next/commit/861bbe30ec88c77c2cdf102c28f8613155ff5172))
* **deps:** update rust crate reqwest to 0.13 ([248f7c2](https://github.com/loonghao/rez-next/commit/248f7c2b4f7e3c45bb164da642dfcc65ccb6598b))
* **deps:** update rust crate sha2 to 0.11 ([215870b](https://github.com/loonghao/rez-next/commit/215870bef3aac47e1a11f9ed5702ecae38a6c76a))
* **deps:** update rust crate toml to 0.9 ([32aab45](https://github.com/loonghao/rez-next/commit/32aab459b0f763b10f89c6ee94628b715fc65c9e))
* **deps:** update rust crate toml to v1 ([#83](https://github.com/loonghao/rez-next/issues/83)) ([21815de](https://github.com/loonghao/rez-next/commit/21815dec920a72a2647efe77a20de5724cb1dab5))
* **deps:** update rust crate whoami to v2 ([2749f2b](https://github.com/loonghao/rez-next/commit/2749f2b286229cbd20d19ad096fe5957ac364429))
* **deps:** update rust crate windows-sys to 0.61 ([cd1f2c2](https://github.com/loonghao/rez-next/commit/cd1f2c21ae18a2124714fd5e75cde14f0a51fe3c))
* **docs,ci:** remove private-intra-doc-links in python_ast_parser; create venv before maturin develop in CI ([a02ffc7](https://github.com/loonghao/rez-next/commit/a02ffc736f2fba7217f7160bc33083ae2732ce61))
* **docs,ci:** strip=false in pyproject.toml; remove private-intra-doc-links in bind/mod.rs ([cd9e9dc](https://github.com/loonghao/rez-next/commit/cd9e9dcce6b9695be42400fc07df237541aaa719))
* Fix Python code style issues ([2b6bccb](https://github.com/loonghao/rez-next/commit/2b6bccbe7eebedc5e400d65f9e3c8e24bd08be2d))
* **fmt:** cargo fmt + pre-commit + extended Python tests ([cb21c0d](https://github.com/loonghao/rez-next/commit/cb21c0d7ec5c4eed269d29df033cecd00645a97b))
* Implement version parsing validation and resolve CI configuration issues ([bd122f0](https://github.com/loonghao/rez-next/commit/bd122f0e53fe37955887eac6f8124c6e0abfc36b))
* **lint:** resolve all clippy warnings across workspace ([7d5b45b](https://github.com/loonghao/rez-next/commit/7d5b45b7acdcdd9c07e89288129434dc369afd61))
* **package:** correct Compatible (~=) version constraint logic and re-enable tests ([0d4935e](https://github.com/loonghao/rez-next/commit/0d4935e167a435a9bb0e48d9fd2c08348c918675))
* **package:** Cycle 83 — migrate bincode 1.3 -&gt; 2.0 with serde compat API [iteration-done] ([e380396](https://github.com/loonghao/rez-next/commit/e380396ae664da23da23649cdc2a957dd08a3baa))
* **pip:** Cycle 39 — replace silent stubs with NotImplementedError; delete dead optimized_solver [iteration-done] ([e0046ff](https://github.com/loonghao/rez-next/commit/e0046ff02e119a1988ff5ebaf0fe6db015ed3684))
* **python:** align pymodule name with maturin module-name config ([f2a8b4c](https://github.com/loonghao/rez-next/commit/f2a8b4cfa0e6b386281fc99e3fce93137db17b05))
* **python:** ensure _native extension initialized before submodule import in all shim files ([5c702d6](https://github.com/loonghao/rez-next/commit/5c702d6f1aa0c4549cf5a47d54fdf6688d08e146))
* **python:** fix config/system submodule overwrite causing ModuleNotFoundError ([a8b67bb](https://github.com/loonghao/rez-next/commit/a8b67bb27643edd4ce668b9f3dbf9352eb798ba9))
* **python:** register all submodules in sys.modules to fix dotted imports ([93b2eea](https://github.com/loonghao/rez-next/commit/93b2eea36825c8719d830f3d10d5dddf2ca5c6f2))
* **python:** register pyo3 submodules in sys.modules for dotted-path imports ([87cda78](https://github.com/loonghao/rez-next/commit/87cda787f61049840ff240cf549960ab73094cd2))
* remove python-bindings feature and fix CI --all-features build ([#67](https://github.com/loonghao/rez-next/issues/67)) ([d6329db](https://github.com/loonghao/rez-next/commit/d6329dbb9476c462a7692f72c604734e5ae566aa))
* replace reusable CI with custom workflow and add trigger-release-build ([6700dbc](https://github.com/loonghao/rez-next/commit/6700dbcf1e475089eb1d60d5c57a1b886784b098)), closes [#71](https://github.com/loonghao/rez-next/issues/71)
* **repository:** Cycle 69 — SIMDPatternMatcher exact filename matching + 12 precision tests [iteration-done] ([97de9e9](https://github.com/loonghao/rez-next/commit/97de9e9b0b9b4a9ae07e94388a0b2408a92b96c6))
* **repository:** Cycle 83c — unify SimpleRepository multi-format scanning via PACKAGE_FILENAMES [iteration-done] ([53abfa1](https://github.com/loonghao/rez-next/commit/53abfa1effa6661607ca19f29a539f704075d8ab))
* resolve all clippy warnings and enable workspace lint inheritance ([43f1f0a](https://github.com/loonghao/rez-next/commit/43f1f0a1938bf78ef31bfc8deb1ab0878bc75a29))
* resolve compilation errors and test failures in rez-next-version ([07b8866](https://github.com/loonghao/rez-next/commit/07b88665ee3b3f796cdf446ea4da5ebe9245bac1))
* resolve compilation errors and update CI configuration ([ac55367](https://github.com/loonghao/rez-next/commit/ac55367fabde003e9fd8ccc430ccd24e9d36a2e3))
* resolve issues 108, 109, 110 - test markers and performance monitoring ([#111](https://github.com/loonghao/rez-next/issues/111)) ([7a0bf9c](https://github.com/loonghao/rez-next/commit/7a0bf9c291594c908f0151103a80e9e63b6e98d3))
* Resolve Python binding imports and update project structure ([3d744d0](https://github.com/loonghao/rez-next/commit/3d744d08a39de5bee664d0ca7999e21ec446e8d0))
* resolve release-plz configuration and python-bindings feature warnings ([c61ff56](https://github.com/loonghao/rez-next/commit/c61ff5615958b65caf7173b9022cebb19924c259))
* resolve security audit vulnerabilities (RUSTSEC-2026-0007, RUSTSEC-2026-0002) ([8c92f1b](https://github.com/loonghao/rez-next/commit/8c92f1bd1002cfa8d390cbad01bbf535396dcdef))
* resolve test failures and warnings in rez-next-cache ([60b8885](https://github.com/loonghao/rez-next/commit/60b88850c008582da495157eabf37c7b92438bd1))
* Restore Python bindings and improve CI configuration ([6d10671](https://github.com/loonghao/rez-next/commit/6d106716a41c03333818b8ea5afb2a754afc5e23))
* **rex:** Cycle 62 — stop() now aborts action processing + split executor tests [iteration-done] ([c4ba991](https://github.com/loonghao/rez-next/commit/c4ba9910f87648a5a473af78e9823cb8e7cfaa0f))
* shorten keywords to meet crates.io 20-character limit ([52528e4](https://github.com/loonghao/rez-next/commit/52528e437923f0bacb4234f3b19c0bf0b36e50a4))
* **solver:** RezCoreError::SolverError -&gt; Solver + test(solver,platform): add 12 new tests [iteration-done] ([2534c3b](https://github.com/loonghao/rez-next/commit/2534c3b447aefd38ac90dc0a8239048ce7f5d25d))
* **tests:** Cycle 38b — eliminate all clippy warnings (0 warnings) ([131a0bb](https://github.com/loonghao/rez-next/commit/131a0bb235504378ea8f028c4e029a00cf45ff58))
* Update CI workflows and fix code style issues ([5505e18](https://github.com/loonghao/rez-next/commit/5505e18d4649aa49c705a7be61e19b639ecbe583))
* **version:** Cycle 38 — implement rez-compatible alpha&lt;numeric token ordering [iteration-done] ([68cb73d](https://github.com/loonghao/rez-next/commit/68cb73db055e137124a968d204b426edb61fc7e4))
* **version:** VersionRange::intersect now returns None for disjoint ranges ([b32f70e](https://github.com/loonghao/rez-next/commit/b32f70e5f944ab24f6276a8307ecb99f3c5a702b))


### ⚡ Performance

* **repository:** Cycle 64 — pre-compile exclude regexes in RepositoryScanner + sort list_packages/get_package_names + concurrent FS tests [iteration-done] ([1ef79ab](https://github.com/loonghao/rez-next/commit/1ef79abf189a742a89e85e3915fe1ffdade33d56))
* **rex:** cache RexParser to eliminate redundant regex compilation ([#114](https://github.com/loonghao/rez-next/issues/114)) ([1ceb5be](https://github.com/loonghao/rez-next/commit/1ceb5be9179fcbfe63ae495add026824a29b86d3))


### ♻️ Refactoring

* **bind:** Cycle 66 — split bind.rs (892L) into bind/{mod,detect,package_gen,utils,tests}.rs + 29 new boundary tests [iteration-done] ([f4fc0ca](https://github.com/loonghao/rez-next/commit/f4fc0caa6a4736be695181844c647e9c5fb932f7))
* **build:** Cycle 42 — split systems.rs (1329L) into 7 sub-modules [iteration-done] ([476facc](https://github.com/loonghao/rez-next/commit/476facccd9120921dd056482f1fdf8799b1066db))
* **build:** Cycle 80c — extract cmd_builder, remove shell-specific strings [iteration-done] ([a5b8b90](https://github.com/loonghao/rez-next/commit/a5b8b90b670d3b06230ceff41ec0b884311324b6))
* **cli:** Cycle 40 — extract expand_home/parse_timestamp to cli::utils [iteration-done] ([71ca72b](https://github.com/loonghao/rez-next/commit/71ca72bfe75c72874e6783193363b83c4bc07e2d))
* **cli:** Cycle 84 — split pkg_cache and search_v2 into focused submodules [iteration-done] ([5cebcf7](https://github.com/loonghao/rez-next/commit/5cebcf7a50e2b09b7b38a7441af25f24339ca486))
* **cli:** Cycle 85 — deduplicate path helpers in build.rs; expand filter.rs tests [iteration-done] ([f461318](https://github.com/loonghao/rez-next/commit/f4613187d93edbc020070842d10fd8fda52cc94d))
* **context:** Cycle 50 — split tests.rs (1374L) into 9 focused sub-modules [iteration-done] ([4aa3b1d](https://github.com/loonghao/rez-next/commit/4aa3b1d19155cdcb42e96c9161d8c50b334e71e6))
* **package,repository:** Cycle 65 — split oversized files into submodules + HashSet O(1) include_filenames in scanner [iteration-done] ([a3f103c](https://github.com/loonghao/rez-next/commit/a3f103c1816287eaf9ee519373f86efc343bf9b0))
* **package:** Cycle 41 — split python_ast_parser.rs (1395L) into 5 sub-modules [iteration-done] ([4357c16](https://github.com/loonghao/rez-next/commit/4357c163516f5569807001b99570081078a0d931))
* **package:** Cycle 53 — split serialization.rs (1454L) into 5 sub-modules [iteration-done] ([60613c9](https://github.com/loonghao/rez-next/commit/60613c91985fec3c4d26f8a41811100361e17ff4))
* **python:** Cycle 52 — split lib.rs (1655L→490L) into 6 focused function modules [iteration-done] ([f312c32](https://github.com/loonghao/rez-next/commit/f312c32e64fcfbf6deca471cea277c80a40fd948))
* **python:** Cycle 82 — shared Tokio runtime, fix get_tools() path, cross-platform REZ_CONTEXT_FILE [iteration-done] ([f688da0](https://github.com/loonghao/rez-next/commit/f688da01ac2ec11b97b505c52a9d571bca4c335f))
* **python:** Cycle 83b — extract shared runtime module, fix all per-call Runtime::new() in bindings [iteration-done] ([199dac4](https://github.com/loonghao/rez-next/commit/199dac40e158893bc89d4b2b7f153a5d08603fd0))
* **repository:** Cycle 70 — extract HP scanner tests + REZ_PACKAGE_FILENAMES DRY [iteration-done] ([ac60f2a](https://github.com/loonghao/rez-next/commit/ac60f2ad998dcde3b7fa2b49df24bf5dc09e7f51))
* **repository:** Cycle 80b — rename PrefetchPredictor tests to explicit smoke tests [iteration-done] ([d93c08e](https://github.com/loonghao/rez-next/commit/d93c08e8e3e82d861e7d89e9ca67f0abe628eb0e))
* **repository:** remove dead AsyncRepositoryManager, extract deduplicate_packages as free function [iteration-done] ([ef990dd](https://github.com/loonghao/rez-next/commit/ef990dd8c05c544454ffdc8be93641bf89ad3803))
* **repository:** rename RepositoryManager to AsyncRepositoryManager to fix ambiguous_glob_reexports warning [iteration-done] ([5c7a5db](https://github.com/loonghao/rez-next/commit/5c7a5db16a0b528a50e417a9b60a635dbc5b6dae))
* **solver:** Cycle 51 — extract ResolutionState + split dependency_resolver tests (1260L→308L) [iteration-done] ([c3d50f3](https://github.com/loonghao/rez-next/commit/c3d50f38e1e94a966abea651cbc53df96b5e72c0))
* **tests:** Cycle 31+32 — split oversized test files into &lt;=1000-line modules [iteration-done] ([27dcc4b](https://github.com/loonghao/rez-next/commit/27dcc4b143c0523db5c9f4e88e91b19d61df9816))
* **tests:** Cycle 36 — extract shared build_test_repo into solver_helpers.rs [iteration-done] ([888a467](https://github.com/loonghao/rez-next/commit/888a46763b828dcd2c4dd876b0ed8352c872132b))
* **tests:** Cycle 71 — split 3 oversized integration test files [iteration-done] ([b4de88c](https://github.com/loonghao/rez-next/commit/b4de88c9d88829e3637973b0a3492bb8cae5a250))
* **tests:** Cycle 72 — split rez_compat_context_tests (985L-&gt;674L) + new rez_compat_context_bind_tests (336L, 13 tests) + accept cleanup-agent improvements [iteration-done] ([3ae4673](https://github.com/loonghao/rez-next/commit/3ae467375dc473e36a5975c906c2bd0ff76cb4ba))
* **tests:** Cycle 73 — split rez_compat_solver_tests (943L) into 3 focused files: solver (228L), package_commands (225L), requirement (316L) [iteration-done] ([132ec43](https://github.com/loonghao/rez-next/commit/132ec4381e6dc5166c31fc73daf2f4a4289938bd))
* **tests:** Cycle 74 — split real_repo_integration (1000L) into 3 focused files: scan+parse (363L), resolve (403L), context+e2e (407L) [iteration-done] ([dfa5d7f](https://github.com/loonghao/rez-next/commit/dfa5d7f4fa16ae3d78cd00b2946a68dac8482109))
* **tests:** Cycle 75 — split rez_compat_late_tests (942L) into 3 focused files: activation (451L), config (140L), diff_status (257L) [iteration-done] ([72430ad](https://github.com/loonghao/rez-next/commit/72430adb2aebc403e82cb14d1e6c7ed211dd757b))
* **tests:** Cycle 76 — split rez_solver_graph_tests (941L) + rez_solver_platform_tests (924L) into 4 focused files [iteration-done] ([41b84a0](https://github.com/loonghao/rez-next/commit/41b84a0a7c5e1b5ec12e75473fb4d33ec71d8b9a))
* **tests:** Cycle 77 — delete 3 empty migration shells + remove 4 overlapping cycle tests from compat [iteration-done] ([ac74b64](https://github.com/loonghao/rez-next/commit/ac74b644cfae0236ee6d288ac3875eb153d17efe))
* **tests:** Cycle 80 — extract shared real_repo helpers, expand .gitignore [iteration-done] ([718697b](https://github.com/loonghao/rez-next/commit/718697b0b5a37e9b1a3b2615f2bb3905788cbf30))
* **tests:** split rez_solver_advanced_tests.rs (1910→631 lines) into 3 modules + 7 new tests [iteration-done] ([4c4c02f](https://github.com/loonghao/rez-next/commit/4c4c02f6b93cd72bc62aa89f2e02cdca40d342f6))
* **version:** Cycle 54 — split range.rs (1187L→767L) tests into range_tests.rs [iteration-done] ([9a09103](https://github.com/loonghao/rez-next/commit/9a09103e7c3cc803b967284107af9f21cfa635fb))

## [0.1.8](https://github.com/loonghao/rez-next/compare/v0.1.7...v0.1.8) (2026-04-07)


### 🚀 Features

* add self-update command and update README with badges and install instructions ([#117](https://github.com/loonghao/rez-next/issues/117)) ([a967b93](https://github.com/loonghao/rez-next/commit/a967b93b525cfe7a87e1d7e091bcff8f5ecc0b55))

## [0.1.7](https://github.com/loonghao/rez-next/compare/v0.1.6...v0.1.7) (2026-04-07)


### 🐛 Bug Fixes

* **ci:** resolve win-msvc test race, security audit permissions, and yanked dep ([#113](https://github.com/loonghao/rez-next/issues/113)) ([9ba145b](https://github.com/loonghao/rez-next/commit/9ba145b7134a5abdf7bee2a4aa494fd932b8b818))
* resolve issues 108, 109, 110 - test markers and performance monitoring ([#111](https://github.com/loonghao/rez-next/issues/111)) ([7a0bf9c](https://github.com/loonghao/rez-next/commit/7a0bf9c291594c908f0151103a80e9e63b6e98d3))


### ⚡ Performance

* **rex:** cache RexParser to eliminate redundant regex compilation ([#114](https://github.com/loonghao/rez-next/issues/114)) ([1ceb5be](https://github.com/loonghao/rez-next/commit/1ceb5be9179fcbfe63ae495add026824a29b86d3))

## [0.1.6](https://github.com/loonghao/rez-next/compare/v0.1.5...v0.1.6) (2026-04-06)


### 🚀 Features

* **deps:** upgrade dependencies + Python 3.7 CI + E2E tests + auto-improve Cycles 70-90 ([0aa7024](https://github.com/loonghao/rez-next/commit/0aa70242ee844d17791255dd323c8466a9405ba7))
* **logging:** Cycle 35 — replace eprintln! with tracing::warn! in library code [iteration-done] ([5f96bac](https://github.com/loonghao/rez-next/commit/5f96bac806e886a70d7449899877bf77d33a2221))
* **repository:** Cycle 63 — support package.py in FileSystemRepository + variants tests + split filesystem tests [iteration-done] ([a70d978](https://github.com/loonghao/rez-next/commit/a70d97858461d9be10b5b7b45c3e04f3f75162b7))
* squash merge auto-improve (Cycle 64-68) — solver/context/build tests, bind/repo refactors, Python binding improvements, fmt fixes ([fa4cbd3](https://github.com/loonghao/rez-next/commit/fa4cbd3424de013b31568c504a542baadec48c07))
* squash merge auto-improve branch - solver tests, benchmarks, cleanup ([8eb4d28](https://github.com/loonghao/rez-next/commit/8eb4d28b4cd400e252a15abd07507b608655e9c1))
* **version:** improve token comparison + 6 prerelease ordering tests (Cycle 29) [iteration-done] ([d902406](https://github.com/loonghao/rez-next/commit/d90240662cd2097c7daa482ddcf95f920c681497))


### 🐛 Bug Fixes

* **ci:** drop --release from maturin develop to avoid --include-debuginfo/--strip conflict ([da8442e](https://github.com/loonghao/rez-next/commit/da8442e1d4c8844cf1ad3bbd0e419ee7840c80fb))
* **ci:** remove global strip=true from pyproject.toml to fix maturin develop abi3 conflict ([28c2694](https://github.com/loonghao/rez-next/commit/28c269463d50a1547b718a97167f8dc7c30cc151))
* **ci:** rustfmt format all files and regenerate Cargo.lock to fix checksum mismatch ([05f6492](https://github.com/loonghao/rez-next/commit/05f6492dbde81a2cf2a9da520c1c05f1d235b3bf))
* **deps:** Cycle 79 — fix Windows path separator bug, pyo3/bincode/whoami v2 migration, list_bound_packages_in contract tests [iteration-done] ([5304bc9](https://github.com/loonghao/rez-next/commit/5304bc9c77e5f95fe3cf7887f661f41887000332))
* **deps:** update rust crate bincode to v3 ([f360f7d](https://github.com/loonghao/rez-next/commit/f360f7d169c07def4f05626df3121a15c7f4a312))
* **deps:** update rust crate pyo3 to 0.28 ([861bbe3](https://github.com/loonghao/rez-next/commit/861bbe30ec88c77c2cdf102c28f8613155ff5172))
* **deps:** update rust crate whoami to v2 ([2749f2b](https://github.com/loonghao/rez-next/commit/2749f2b286229cbd20d19ad096fe5957ac364429))
* **docs,ci:** remove private-intra-doc-links in python_ast_parser; create venv before maturin develop in CI ([a02ffc7](https://github.com/loonghao/rez-next/commit/a02ffc736f2fba7217f7160bc33083ae2732ce61))
* **docs,ci:** strip=false in pyproject.toml; remove private-intra-doc-links in bind/mod.rs ([cd9e9dc](https://github.com/loonghao/rez-next/commit/cd9e9dcce6b9695be42400fc07df237541aaa719))
* **package:** Cycle 83 — migrate bincode 1.3 -&gt; 2.0 with serde compat API [iteration-done] ([e380396](https://github.com/loonghao/rez-next/commit/e380396ae664da23da23649cdc2a957dd08a3baa))
* **pip:** Cycle 39 — replace silent stubs with NotImplementedError; delete dead optimized_solver [iteration-done] ([e0046ff](https://github.com/loonghao/rez-next/commit/e0046ff02e119a1988ff5ebaf0fe6db015ed3684))
* **python:** ensure _native extension initialized before submodule import in all shim files ([5c702d6](https://github.com/loonghao/rez-next/commit/5c702d6f1aa0c4549cf5a47d54fdf6688d08e146))
* **repository:** Cycle 69 — SIMDPatternMatcher exact filename matching + 12 precision tests [iteration-done] ([97de9e9](https://github.com/loonghao/rez-next/commit/97de9e9b0b9b4a9ae07e94388a0b2408a92b96c6))
* **repository:** Cycle 83c — unify SimpleRepository multi-format scanning via PACKAGE_FILENAMES [iteration-done] ([53abfa1](https://github.com/loonghao/rez-next/commit/53abfa1effa6661607ca19f29a539f704075d8ab))
* **rex:** Cycle 62 — stop() now aborts action processing + split executor tests [iteration-done] ([c4ba991](https://github.com/loonghao/rez-next/commit/c4ba9910f87648a5a473af78e9823cb8e7cfaa0f))
* **solver:** RezCoreError::SolverError -&gt; Solver + test(solver,platform): add 12 new tests [iteration-done] ([2534c3b](https://github.com/loonghao/rez-next/commit/2534c3b447aefd38ac90dc0a8239048ce7f5d25d))
* **tests:** Cycle 38b — eliminate all clippy warnings (0 warnings) ([131a0bb](https://github.com/loonghao/rez-next/commit/131a0bb235504378ea8f028c4e029a00cf45ff58))
* **version:** Cycle 38 — implement rez-compatible alpha&lt;numeric token ordering [iteration-done] ([68cb73d](https://github.com/loonghao/rez-next/commit/68cb73db055e137124a968d204b426edb61fc7e4))


### ⚡ Performance

* **repository:** Cycle 64 — pre-compile exclude regexes in RepositoryScanner + sort list_packages/get_package_names + concurrent FS tests [iteration-done] ([1ef79ab](https://github.com/loonghao/rez-next/commit/1ef79abf189a742a89e85e3915fe1ffdade33d56))


### ♻️ Refactoring

* **bind:** Cycle 66 — split bind.rs (892L) into bind/{mod,detect,package_gen,utils,tests}.rs + 29 new boundary tests [iteration-done] ([f4fc0ca](https://github.com/loonghao/rez-next/commit/f4fc0caa6a4736be695181844c647e9c5fb932f7))
* **build:** Cycle 42 — split systems.rs (1329L) into 7 sub-modules [iteration-done] ([476facc](https://github.com/loonghao/rez-next/commit/476facccd9120921dd056482f1fdf8799b1066db))
* **build:** Cycle 80c — extract cmd_builder, remove shell-specific strings [iteration-done] ([a5b8b90](https://github.com/loonghao/rez-next/commit/a5b8b90b670d3b06230ceff41ec0b884311324b6))
* **cli:** Cycle 40 — extract expand_home/parse_timestamp to cli::utils [iteration-done] ([71ca72b](https://github.com/loonghao/rez-next/commit/71ca72bfe75c72874e6783193363b83c4bc07e2d))
* **cli:** Cycle 84 — split pkg_cache and search_v2 into focused submodules [iteration-done] ([5cebcf7](https://github.com/loonghao/rez-next/commit/5cebcf7a50e2b09b7b38a7441af25f24339ca486))
* **cli:** Cycle 85 — deduplicate path helpers in build.rs; expand filter.rs tests [iteration-done] ([f461318](https://github.com/loonghao/rez-next/commit/f4613187d93edbc020070842d10fd8fda52cc94d))
* **context:** Cycle 50 — split tests.rs (1374L) into 9 focused sub-modules [iteration-done] ([4aa3b1d](https://github.com/loonghao/rez-next/commit/4aa3b1d19155cdcb42e96c9161d8c50b334e71e6))
* **package,repository:** Cycle 65 — split oversized files into submodules + HashSet O(1) include_filenames in scanner [iteration-done] ([a3f103c](https://github.com/loonghao/rez-next/commit/a3f103c1816287eaf9ee519373f86efc343bf9b0))
* **package:** Cycle 41 — split python_ast_parser.rs (1395L) into 5 sub-modules [iteration-done] ([4357c16](https://github.com/loonghao/rez-next/commit/4357c163516f5569807001b99570081078a0d931))
* **package:** Cycle 53 — split serialization.rs (1454L) into 5 sub-modules [iteration-done] ([60613c9](https://github.com/loonghao/rez-next/commit/60613c91985fec3c4d26f8a41811100361e17ff4))
* **python:** Cycle 52 — split lib.rs (1655L→490L) into 6 focused function modules [iteration-done] ([f312c32](https://github.com/loonghao/rez-next/commit/f312c32e64fcfbf6deca471cea277c80a40fd948))
* **python:** Cycle 82 — shared Tokio runtime, fix get_tools() path, cross-platform REZ_CONTEXT_FILE [iteration-done] ([f688da0](https://github.com/loonghao/rez-next/commit/f688da01ac2ec11b97b505c52a9d571bca4c335f))
* **python:** Cycle 83b — extract shared runtime module, fix all per-call Runtime::new() in bindings [iteration-done] ([199dac4](https://github.com/loonghao/rez-next/commit/199dac40e158893bc89d4b2b7f153a5d08603fd0))
* **repository:** Cycle 70 — extract HP scanner tests + REZ_PACKAGE_FILENAMES DRY [iteration-done] ([ac60f2a](https://github.com/loonghao/rez-next/commit/ac60f2ad998dcde3b7fa2b49df24bf5dc09e7f51))
* **repository:** Cycle 80b — rename PrefetchPredictor tests to explicit smoke tests [iteration-done] ([d93c08e](https://github.com/loonghao/rez-next/commit/d93c08e8e3e82d861e7d89e9ca67f0abe628eb0e))
* **solver:** Cycle 51 — extract ResolutionState + split dependency_resolver tests (1260L→308L) [iteration-done] ([c3d50f3](https://github.com/loonghao/rez-next/commit/c3d50f38e1e94a966abea651cbc53df96b5e72c0))
* **tests:** Cycle 31+32 — split oversized test files into &lt;=1000-line modules [iteration-done] ([27dcc4b](https://github.com/loonghao/rez-next/commit/27dcc4b143c0523db5c9f4e88e91b19d61df9816))
* **tests:** Cycle 36 — extract shared build_test_repo into solver_helpers.rs [iteration-done] ([888a467](https://github.com/loonghao/rez-next/commit/888a46763b828dcd2c4dd876b0ed8352c872132b))
* **tests:** Cycle 71 — split 3 oversized integration test files [iteration-done] ([b4de88c](https://github.com/loonghao/rez-next/commit/b4de88c9d88829e3637973b0a3492bb8cae5a250))
* **tests:** Cycle 72 — split rez_compat_context_tests (985L-&gt;674L) + new rez_compat_context_bind_tests (336L, 13 tests) + accept cleanup-agent improvements [iteration-done] ([3ae4673](https://github.com/loonghao/rez-next/commit/3ae467375dc473e36a5975c906c2bd0ff76cb4ba))
* **tests:** Cycle 73 — split rez_compat_solver_tests (943L) into 3 focused files: solver (228L), package_commands (225L), requirement (316L) [iteration-done] ([132ec43](https://github.com/loonghao/rez-next/commit/132ec4381e6dc5166c31fc73daf2f4a4289938bd))
* **tests:** Cycle 74 — split real_repo_integration (1000L) into 3 focused files: scan+parse (363L), resolve (403L), context+e2e (407L) [iteration-done] ([dfa5d7f](https://github.com/loonghao/rez-next/commit/dfa5d7f4fa16ae3d78cd00b2946a68dac8482109))
* **tests:** Cycle 75 — split rez_compat_late_tests (942L) into 3 focused files: activation (451L), config (140L), diff_status (257L) [iteration-done] ([72430ad](https://github.com/loonghao/rez-next/commit/72430adb2aebc403e82cb14d1e6c7ed211dd757b))
* **tests:** Cycle 76 — split rez_solver_graph_tests (941L) + rez_solver_platform_tests (924L) into 4 focused files [iteration-done] ([41b84a0](https://github.com/loonghao/rez-next/commit/41b84a0a7c5e1b5ec12e75473fb4d33ec71d8b9a))
* **tests:** Cycle 77 — delete 3 empty migration shells + remove 4 overlapping cycle tests from compat [iteration-done] ([ac74b64](https://github.com/loonghao/rez-next/commit/ac74b644cfae0236ee6d288ac3875eb153d17efe))
* **tests:** Cycle 80 — extract shared real_repo helpers, expand .gitignore [iteration-done] ([718697b](https://github.com/loonghao/rez-next/commit/718697b0b5a37e9b1a3b2615f2bb3905788cbf30))
* **version:** Cycle 54 — split range.rs (1187L→767L) tests into range_tests.rs [iteration-done] ([9a09103](https://github.com/loonghao/rez-next/commit/9a09103e7c3cc803b967284107af9f21cfa635fb))

## [Unreleased]

### Tests

- **build/systems**: Add `#[derive(PartialEq)]` to `BuildStep` to enable `assert_eq!` in tests
- **build/systems/python**: Add mock tests for `PythonBuildSystem`
  - `test_configure_without_rezbuild_succeeds` — configure path when no rezbuild.py
  - `test_compile_no_build_files_skips_gracefully` — compile skip path
  - `test_package_always_succeeds` — static packaging result
  - `test_install_no_build_files_copies_source` — copy-files fallback in install
- **build/systems/nodejs**: Add mock tests for `NodeJsBuildSystem`
  - `test_package_always_succeeds` — static packaging result
  - `test_install_without_dist_copies_source` — install from source when no dist/
  - `test_install_with_dist_dir_copies_dist` — install from dist/ when present
- **build/systems/cargo_build**: Add tests for `CargoBuildSystem`
  - `test_package_returns_ok_regardless_of_cargo_availability` — package() never propagates Err
  - `test_compile_command_uses_release_flag` — release flag logic
  - `test_install_command_includes_release_flag` — install command flag
- **build/systems/mod**: Add 10 `detect` / `detect_with_package` tests using real `tempdir`
  - cmake, make, python (setup.py + pyproject.toml), nodejs, cargo marker-file detection
  - Custom build script priority over CMakeLists.txt
  - rezbuild.py priority over generic file-based detection
  - Explicit `build_system` and `build_command` override paths (nodejs, python, make, build_command)




## [0.1.5](https://github.com/loonghao/rez-next/compare/v0.1.4...v0.1.5) (2026-04-03)


### 🐛 Bug Fixes

* Fix:  ([49ad6c5](https://github.com/loonghao/rez-next/commit/49ad6c5ae3230d73b26b99d511bb1567185c5fd8))
* **ci:** eliminate duplicate release runs and enable PyPI wheel publishing ([49ad6c5](https://github.com/loonghao/rez-next/commit/49ad6c5ae3230d73b26b99d511bb1567185c5fd8))

## [0.1.4](https://github.com/loonghao/rez-next/compare/v0.1.3...v0.1.4) (2026-04-03)


### 🚀 Features

* **release:** squash merge auto-improve into v0.3.0 ([15df936](https://github.com/loonghao/rez-next/commit/15df9369f084309f1b742d9c5a1219d77d3b939c))


### 🐛 Bug Fixes

* **ci:** publish Python wheels to PyPI from release workflow ([35fafa6](https://github.com/loonghao/rez-next/commit/35fafa6023433e392cff91243dffdcdaa9d06000))
* **deps:** update rust crate sha2 to 0.11 ([215870b](https://github.com/loonghao/rez-next/commit/215870bef3aac47e1a11f9ed5702ecae38a6c76a))
* **deps:** update rust crate windows-sys to 0.61 ([cd1f2c2](https://github.com/loonghao/rez-next/commit/cd1f2c21ae18a2124714fd5e75cde14f0a51fe3c))
* **python:** align pymodule name with maturin module-name config ([f2a8b4c](https://github.com/loonghao/rez-next/commit/f2a8b4cfa0e6b386281fc99e3fce93137db17b05))
* **python:** register pyo3 submodules in sys.modules for dotted-path imports ([87cda78](https://github.com/loonghao/rez-next/commit/87cda787f61049840ff240cf549960ab73094cd2))

## [0.1.3](https://github.com/loonghao/rez-next/compare/v0.1.2...v0.1.3) (2026-04-03)


### 🚀 Features

* **bench:** automated performance comparison vs rez Python ([4e027ef](https://github.com/loonghao/rez-next/commit/4e027efe1ddaa51f0355f520fbeb429f06390890))
* comprehensive Rez core implementation with tests and honest documentation ([8095f04](https://github.com/loonghao/rez-next/commit/8095f0476cd445e7217d30b7297f144c44245510))
* comprehensive Rez Python API with 308 compatibility tests ([95cdae7](https://github.com/loonghao/rez-next/commit/95cdae7e8f1cd1243a9d8b7ff9fa55e818855690))
* **test:** add CLI e2e tests for rez-next binary ([b52b63f](https://github.com/loonghao/rez-next/commit/b52b63fc5838af5873ffcff1f40f46ac745809e6))


### 🐛 Bug Fixes

* **bench:** add CRITERION_QUICK mode to prevent CI timeout ([a20f1c7](https://github.com/loonghao/rez-next/commit/a20f1c7680b99a5b9cb820c7cdc7d4658472481f))
* **deps:** update rust crate base64 to 0.22 ([#74](https://github.com/loonghao/rez-next/issues/74)) ([d5fec05](https://github.com/loonghao/rez-next/commit/d5fec050a79f03ceb275379c90c941a29d8fcb52))
* **deps:** update rust crate toml to v1 ([#83](https://github.com/loonghao/rez-next/issues/83)) ([21815de](https://github.com/loonghao/rez-next/commit/21815dec920a72a2647efe77a20de5724cb1dab5))
* **fmt:** cargo fmt + pre-commit + extended Python tests ([cb21c0d](https://github.com/loonghao/rez-next/commit/cb21c0d7ec5c4eed269d29df033cecd00645a97b))
* **python:** fix config/system submodule overwrite causing ModuleNotFoundError ([a8b67bb](https://github.com/loonghao/rez-next/commit/a8b67bb27643edd4ce668b9f3dbf9352eb798ba9))
* **python:** register all submodules in sys.modules to fix dotted imports ([93b2eea](https://github.com/loonghao/rez-next/commit/93b2eea36825c8719d830f3d10d5dddf2ca5c6f2))

## [0.2.0] - 2026-03-30

### Added
- **227 compat tests** (213 → 227): added 14 new integration tests covering:
  - Version range union of disjoint ranges (`test_version_range_union_disjoint`)
  - Pre-release version ordering with rez epoch semantics (`test_version_prerelease_ordering`)
  - Version range exclusive upper bound with rez semantics documentation (`test_version_range_exclusive_upper`)
  - Version range inclusive lower edge (`test_version_range_inclusive_lower_edge`)
  - Rex DSL: `unsetenv` removes variables (`test_rex_unsetenv_removes_var`)
  - Rex DSL: multiple `prepend_path` ordering (`test_rex_multiple_prepend_path_order`)
  - Rex DSL: bash script generation contains exports (`test_rex_bash_script_contains_export`)
  - Package name and version field validation (`test_package_name_non_empty`, `test_package_version_optional`)
  - Requirement name-only parsing (`test_requirement_name_only`)
  - Suite two-context tool management (`test_suite_two_contexts_tool_names`)
  - Suite initial empty status (`test_suite_initial_status`)
  - Solver empty requirements returns empty resolved packages (`test_solver_empty_requirements_returns_empty_package_list`)
  - Solver version conflict handling without panic (`test_solver_version_conflict_detected`)
- Version bump: all workspace crates updated from 0.1.0 to 0.2.0

### Fixed
- Documented rez version semantics: `3.0.1 < 3.0` (shorter = higher epoch), exclusive upper bound `<3.0` includes `3.0.1`



## [0.1.2](https://github.com/loonghao/rez-next/compare/v0.1.1...v0.1.2) (2026-03-28)


### 🐛 Bug Fixes

* replace reusable CI with custom workflow and add trigger-release-build ([6700dbc](https://github.com/loonghao/rez-next/commit/6700dbcf1e475089eb1d60d5c57a1b886784b098)), closes [#71](https://github.com/loonghao/rez-next/issues/71)
* resolve security audit vulnerabilities (RUSTSEC-2026-0007, RUSTSEC-2026-0002) ([8c92f1b](https://github.com/loonghao/rez-next/commit/8c92f1bd1002cfa8d390cbad01bbf535396dcdef))

## [0.1.1](https://github.com/loonghao/rez-next/compare/v0.1.0...v0.1.1) (2026-03-27)


### 🚀 Features

* Add comprehensive CI/CD configuration ([9ad9ac8](https://github.com/loonghao/rez-next/commit/9ad9ac81334cd67f4f6b4c7b09684072546057e1))
* add cross-platform release pipeline with install scripts ([#51](https://github.com/loonghao/rez-next/issues/51)) ([d18d81f](https://github.com/loonghao/rez-next/commit/d18d81fded479e00bee42585a00db14d5e8b236e))
* add experimental warning and clean up unnecessary files ([0d081c7](https://github.com/loonghao/rez-next/commit/0d081c76b7f358c0b348b3458be9faca713feb49))
* add flamegraph performance profiling support ([f9ad778](https://github.com/loonghao/rez-next/commit/f9ad778cddf8822927d09387a886f980d1039e7c))
* complete package.py parsing and prepare for crate.io release ([2c7678f](https://github.com/loonghao/rez-next/commit/2c7678f38b6bb243eba3e9c9c7552f25f80043b1))
* enable rez.exe executable build without Python dependencies ([1f539d5](https://github.com/loonghao/rez-next/commit/1f539d54dd372e9f0fc308013c7a7dd6ec70286f))
* implement comprehensive testing framework with ABI3 support ([cc5fa24](https://github.com/loonghao/rez-next/commit/cc5fa24321b4d367d2622a4b0781c43b840a8062))
* Initialize rez-core Rust project with MVP structure ([778ae5d](https://github.com/loonghao/rez-next/commit/778ae5dea4f1b79eab71798eba3f78c17ff1efa2))
* migrate to release-please and justfile (aligned with clawup) ([#62](https://github.com/loonghao/rez-next/issues/62)) ([afec281](https://github.com/loonghao/rez-next/commit/afec28182ba68a3fed5475968467530b54815399))
* rename project from rez-core to rez-next and add Python integration docs ([cd34c15](https://github.com/loonghao/rez-next/commit/cd34c153cc2ee285b6abf2699346f3afd9d7fcf1))
* setup crate publishing with release-plz automation ([d0751a5](https://github.com/loonghao/rez-next/commit/d0751a520097ab37f2077d6371d49b90b407cc59))
* setup Python bindings configuration ([eebe3e6](https://github.com/loonghao/rez-next/commit/eebe3e69a4f623cfe637b79a8385734cb48997f5))
* simplify CI/CD configuration following pydantic-core best practices ([c780b44](https://github.com/loonghao/rez-next/commit/c780b44bdd55e7c368ab28cefc7a02bee21f7bd8))


### 🐛 Bug Fixes

* add version numbers to internal dependencies and resolve package compilation issues ([2581b2d](https://github.com/loonghao/rez-next/commit/2581b2d89198b8b2a188dd4283c6222af7847b55))
* CI compilation errors and release workflow alignment with clawup ([#58](https://github.com/loonghao/rez-next/issues/58)) ([78b578e](https://github.com/loonghao/rez-next/commit/78b578e93bcb78eb044e19e706842b44be58867c))
* Fix Python code style issues ([2b6bccb](https://github.com/loonghao/rez-next/commit/2b6bccbe7eebedc5e400d65f9e3c8e24bd08be2d))
* Implement version parsing validation and resolve CI configuration issues ([bd122f0](https://github.com/loonghao/rez-next/commit/bd122f0e53fe37955887eac6f8124c6e0abfc36b))
* remove python-bindings feature and fix CI --all-features build ([#67](https://github.com/loonghao/rez-next/issues/67)) ([d6329db](https://github.com/loonghao/rez-next/commit/d6329dbb9476c462a7692f72c604734e5ae566aa))
* resolve all clippy warnings and enable workspace lint inheritance ([43f1f0a](https://github.com/loonghao/rez-next/commit/43f1f0a1938bf78ef31bfc8deb1ab0878bc75a29))
* resolve compilation errors and test failures in rez-next-version ([07b8866](https://github.com/loonghao/rez-next/commit/07b88665ee3b3f796cdf446ea4da5ebe9245bac1))
* resolve compilation errors and update CI configuration ([ac55367](https://github.com/loonghao/rez-next/commit/ac55367fabde003e9fd8ccc430ccd24e9d36a2e3))
* Resolve Python binding imports and update project structure ([3d744d0](https://github.com/loonghao/rez-next/commit/3d744d08a39de5bee664d0ca7999e21ec446e8d0))
* resolve release-plz configuration and python-bindings feature warnings ([c61ff56](https://github.com/loonghao/rez-next/commit/c61ff5615958b65caf7173b9022cebb19924c259))
* resolve test failures and warnings in rez-next-cache ([60b8885](https://github.com/loonghao/rez-next/commit/60b88850c008582da495157eabf37c7b92438bd1))
* Restore Python bindings and improve CI configuration ([6d10671](https://github.com/loonghao/rez-next/commit/6d106716a41c03333818b8ea5afb2a754afc5e23))
* shorten keywords to meet crates.io 20-character limit ([52528e4](https://github.com/loonghao/rez-next/commit/52528e437923f0bacb4234f3b19c0bf0b36e50a4))
* Update CI workflows and fix code style issues ([5505e18](https://github.com/loonghao/rez-next/commit/5505e18d4649aa49c705a7be61e19b639ecbe583))

## [0.1.0] - 2024-12-22

### Added
- Core Architecture: Modular crate ecosystem with workspace configuration
- Ultra-fast version parsing (117x improvement over Python rez)
- Advanced package.py parsing with RustPython AST
- Intelligent dependency resolution with A* heuristic algorithms
- Multi-level intelligent caching with predictive preheating
- Rex command language interpreter
- Python bindings via PyO3 with ABI3 compatibility (Python 3.8+)
- Cross-platform support (Windows, macOS, Linux)
