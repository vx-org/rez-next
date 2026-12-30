# 在编辑器和启动器中使用 rez-next

编辑器可以在输入依赖时提示包名和版本。用户选好环境后，再解析依赖并启动程序。
这两步共用一次会话，切换项目时新建会话，安装、删除或修改包后调用 `refresh()`。

| 项目 | 从这里开始 |
| --- | --- |
| Rust | [运行时接口](rust-integration.md) 提供 `RezRuntime::new(paths)?.session()` |
| Python | 使用本次构建的 wheel，从 `rez_next.runtime` 导入 `Session` |
| Node.js 和 TypeScript | 安装与系统和 CPU 匹配的 [npm 压缩包](../sdk/node/) |
| C++17 | 解压 [CMake 开发包](../sdk/cpp/)，将解压目录加入 `CMAKE_PREFIX_PATH` |
| 语言服务器 | [补全适配器](../examples/rez-lsp-integration/) 实现了 `rez-lsp-server` 0.1.4 的公开接口 |

## 多个 local/release 仓库

`local_packages_path` 和 `release_packages_path` 继续保持单路径兼容。
新增的 `local_packages_paths` 与 `release_packages_paths` 接受有顺序的路径列表。
第一个路径是 build/release 命令使用的目标，其余路径参与包发现。重复路径会被去重。

```yaml
local_packages_paths:
  - ~/studio/packages/local
  - ~/studio/packages/local-secondary
release_packages_paths:
  - ~/studio/packages/release
  - ~/studio/packages/archive
```

复数配置为空时会回退到原有的单数配置，因此现有 `rezconfig.py` 和 Python 调用方式无需修改。

## 可选依赖和虚拟包

包定义可以使用 `optional_requires` 声明弱依赖。可选包不存在时不会导致 strict resolve 失败。
如果该包已经进入当前解析，它的可选依赖仍然会约束版本选择。

```python
name = "maya_tools"
version = "1.0"
optional_requires = ["arnold-7"]
```

使用 `provides` 可以让一个真实包提供虚拟 family。Rust solver、Python、Node.js 和 C++ session
都会把虚拟名称解析到真实包的 payload。

```python
name = "studio_python"
version = "3.11.8"
provides = ["python_runtime"]
```

## 可扩展的解析元数据

四种 SDK 返回的已解析包都包含 `metadata`。它同时承载自定义包属性和
`optional_requires`、`provides` 等内置兼容字段。新增包属性时可以沿用这条
通道，不必为每种语言重复增加结构字段。

Python 和 Node.js 保留 JSON 值类型。C++17 将每个 metadata 值作为 UTF-8
JSON 字符串返回，以保持 ABI 简单且可向后扩展。

## 脱敏环境计划投影（`EnvironmentPlan`）

面向 agent 或只读回执场景，可通过脱敏投影只获取已解析包元数据与排序后的环境变量键名，避免在日志或回执中暴露明文环境值：

- Rust：`session.resolve(requests).await?.redacted_plan()`
- Python：`session.resolve_plan(requests)`
- Node.js / TypeScript：`await session.resolvePlan(requests)`
- C++17：`session->resolve_plan(requests)`

## 可扩展的 package cache 事件

Rust package 核心提供可序列化的 `CacheEvent` 协议，供 payload cache 集成使用。
事件区分 `lookup`、`add`、`remove` 和 `clean`，并在适用时携带 variant handle、
状态、路径、强制标志和清理统计。Python 文件型 `PackageCache` 通过
`add_hook(callback)` 暴露这份协议，回调收到的字典字段保持稳定。回调异常会与
cache 结果隔离。

Node.js 现在通过 `PackageCache` 提供 `addHook`、`removeHook` 和 `clearHooks`。
C++ 通过 `rez_next/package_cache.hpp` 提供 `PackageCacheClient`，包括
`add_hook`、`clear_hooks` 和 `flush_events`。两个适配层都沿用 Rust 事件结构，
并把回调异常与 cache 结果隔离。C++ 使用 UTF-8 JSON 传递事件，以保持 ABI 的可扩展性。

## 试用本地包库

以下示例假设 `~/packages/python/3.11.0/package.py` 存在。把包名替换成你的实际依赖即可。

```python
from pathlib import Path
from rez_next.runtime import Session

session = Session([Path.home() / "packages"], parent={})
print(session.packages("py", limit=10))
print(session.versions("python", "3."))
print(session.complete("~python-3.", limit=10))

resolved = session.resolve(["python-3"])
for package in resolved["packages"]:
    print(package["name"], package["version"], package["root"])
```

在 Node.js 中，查询和解析都返回 Promise。

```js
const { Session, spawnResolved } = require('@vx-org/rez-next')

async function run(repo, program) {
  const session = new Session([repo])
  const candidates = await session.complete('python-3.', 10)
  if (!candidates.length) return
  const context = await session.resolve([candidates[0]])
  const child = spawnResolved(context, program, ['--version'])
  child.stdout.pipe(process.stdout)
  child.stderr.pipe(process.stderr)
  return child
}
```

启动程序时优先传入可信可执行文件的绝对路径。Python、Node.js 和 C++ 会话默认使用空的
父环境。若要保留某些变量，请显式传入所需的键值。解析结果只用于子进程，不修改编辑器自身的环境。
环境中可能包含凭据，诊断日志只需记录选中的包和版本。

## 补全和启动的区别

- `complete("!python-3.")` 保留冲突符号，`complete("~python>=3.")` 保留弱依赖和比较符。
  把返回值整体替换到引号内。版本按 Rez 的规则从新到旧排列。
- 补全没有匹配项时返回空列表。必需依赖缺失或版本冲突时，解析会报错。
- 前缀查询遇到损坏的定义时会保留其他候选项。在 Python 和 C++ 会话中调用 `skipped_families()`，
  在 Node.js 中调用 `skippedFamilies()`，可查看跳过的包族。对指定包调用 `versions()` 可取得具体错误。
- 包含复杂 Python 环境逻辑的包，仍可从静态声明读取名称和版本。无法完整执行的命令会阻止激活。
  Python 的 `PackageFamily.is_metadata_only` 可用于提示用户。纯注释占位文件不会产生候选项。
- 如需运行[受信任的 Python 脚本](rez-compatibility.md#trusted-python-activation)，请在宿主进程中
  将 `REZ_NEXT_TRUSTED_PYTHON` 设为 CPython 解释器的绝对路径。四种 SDK 共用这项设置。
  补全和解析依赖时不会运行脚本，生成环境时才执行选中版本的动态函数。脚本使用当前用户的权限，
  请只对可信仓库启用。子进程会拦截常见的文件写入、注册表修改和外部进程启动操作。
- 本地开发包有时通过目录链接指向工作区。确认目标可信后，再打开 Python 的 `follow_links=True`、
  Node.js 的 `followLinks: true`、Rust 的 `with_package_links(true)` 或 C++ 的
  `SessionOptions::follow_links`。默认的离线包模式跳过这些目录链接。
- 指定目标平台时，要同时提供平台和架构，并使用仓库实际声明的名称。选择目标不会模拟另一种操作系统。

## 验证和交付

[性能实测](runtime-benchmarks.md)记录了完整的测试条件和复现命令。8 个轻量变体在 Linux 上的
构建耗时中位数从 547.26 毫秒降到 70.22 毫秒。实际项目如果大部分时间用于编译业务代码，
整体节省比例会更小。

在仓库根目录运行 `vx just sdk-package`，会在 `dist/portable-sdk` 生成当前平台的两份原生包，
再用空白 npm 项目和独立 CMake 工程安装验证。Windows 的 C++ 包使用 MSVC。
请直接安装本次生成的文件。源码树的版本号可能与已经公开发布的版本相同。

用 `vx just upstream-contract` 在隔离环境里验证原版 Rez 3.4.0，
再用 `vx just py-ci` 检查 rez-next。两个发行包都提供 `rez` 导入名，应分开安装。
支持范围和发布检查见[生产就绪说明](production-readiness.md)。

可以用安装了本次 wheel 的 Python 运行
`python scripts/check_bound_python.py /path/to/upstream/rez-bind`。脚本使用原版工具
在临时目录绑定系统包和 Python，检查变体根目录与模块搜索路径，最后真正启动绑定的解释器。
Windows 上应把基础解释器的 DLL 所在目录放入显式父环境的 `PATH`。

## CMake 与 Maya 插件构建示例

仓库中的 [`examples/maya-plugin-cmake`](../examples/maya-plugin-cmake/)
提供了一个 C++17 Maya 插件模板。`package.py` 管理 CMake，并可选取 Maya
包。真实 Maya SDK 通过 `MAYA_LOCATION` 传入：

```powershell
rez-next env --paths $env:REZ_PACKAGES_PATH cmake-3 maya-2024 -- `
  python examples/maya-plugin-cmake/build.py --maya-location $env:MAYA_LOCATION
```

仓库同时提供了只用于 CI smoke test 的 fake Maya 头文件。运行
`vx just maya-plugin-test` 可以在没有 Autodesk Maya 的机器上验证 CMake
配置、C++ 编译和 `.mll/.bundle/.so` 输出命名。后续接入 Aura View 源码时，
可以保留这个 package/CMake 边界。
