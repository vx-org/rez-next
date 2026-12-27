# rez-next Python 集成

## 状态

Python 绑定**已经实现**，位于 `crates/rez-next-python`，并通过 `rez_next` Python 包对外暴露。

## 当前状态

- 原生绑定基于 PyO3 构建，并使用 `abi3-py39`
- 扩展模块暴露为 `rez_next._native`
- Python shim 模块保持了 Rez 风格的导入接口，例如 `rez_next.version`、`rez_next.packages_`、`rez_next.resolved_context`
- 更完整的模块矩阵与兼容性说明以根目录 `README.md` 为准

## 本地开发

```bash
just py-build
just py-test
```

如果需要直接执行底层命令，可使用：

```bash
cd crates/rez-next-python
vx maturin develop
vx pytest tests/ -v --tb=short
```

## package cache 事件钩子

文件型 payload cache 提供观察型事件接口，可以使用
`add_hook(callback)`、`remove_hook(hook_id)` 和 `clear_hooks()` 注册或移除
回调。回调会收到一个字典，覆盖 `lookup`、`add`、`remove` 和 `clean` 四类
操作。事件字段在各语言适配层保持一致。

```python
from rez_next.package_cache import PackageCache

cache = PackageCache("/var/tmp/rez-cache")
hook_id = cache.add_hook(
    lambda event: print(event["operation"], event["status_name"])
)
cache.clear_hooks()
```

事件字段包括 `operation`、`handle`、`status`、`status_name`、`path`、
`source_root`、`force`、`entries_deleted` 和 `bytes_deleted`。回调异常会被
cache 忽略，因此遥测逻辑不会改变 cache 的结果。Rust 核心提供可序列化的
`CacheEvent` 结构，后续 Node 和 C++ 适配层可以直接复用同一份事件协议。

## 示例

```python
import rez_next as rez
from rez_next.packages_ import get_latest_package

pkg = get_latest_package("python")
ctx = rez.resolve_packages(["python-3.9"])
print(pkg.name, ctx.status)
```


## 许可证

[Apache License 2.0](../LICENSE)
