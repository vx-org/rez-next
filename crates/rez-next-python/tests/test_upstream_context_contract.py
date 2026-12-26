"""Run the common tests against either an installed Rez wheel or rez-next."""

import os
import sys
from pathlib import Path

import pytest
from rez.resolved_context import ResolvedContext
from rez.version import Version, VersionRange


@pytest.fixture
def repository(tmp_path):
    repo = tmp_path / "studio packages"
    for name, version, body in (
        ("sdk_python", "3.9.0", ""),
        ("sdk_python", "3.11.0", ""),
        (
            "sdk_app",
            "1.0",
            """requires = ["sdk_python-3"]
tools = ["sdk_tool"]
def commands():
    env.PATH.prepend("{root}/bin")
    env.SDK_ROOT = "{root}"
""",
        ),
    ):
        folder = repo / name / version
        folder.mkdir(parents=True)
        (folder / "package.py").write_text(
            f"name = '{name}'\nversion = '{version}'\n{body}\n", encoding="utf-8"
        )
    return repo


def test_late_requirements_and_dynamic_activation(repository, monkeypatch):
    monkeypatch.setenv("REZ_NEXT_TRUSTED_PYTHON", sys.executable)
    monkeypatch.setenv("USE_LEGACY_ENGINE", "1")
    folder = repository / "converter" / "2.0.dev"
    folder.mkdir(parents=True)
    (folder / "package.py").write_text(
        """name = "converter"
version = "2.0.dev"
@late()
def requires():
    import os
    if "USE_LEGACY_ENGINE" in os.environ:
        return ["sdk_python-3.9"]
    return ["sdk_python-3.11"]
def pre_commands():
    env.PREPARED = "ready"
def commands():
    import os
    def output_directory(number):
        return os.path.join(str(this.root), "output", str(number))
    try:
        number = int(str(version.major))
    except ValueError:
        stop("expected a numeric major version")
    if not building and "sdk_python" in resolve:
        env.OUTPUT_DIR = output_directory(number)
def post_commands():
    try:
        env.STATUS = str(env.PREPARED) + "-" + str(resolve["sdk_python"].version)
    except KeyError:
        stop("engine missing")
""",
        encoding="utf-8",
    )
    ctx = ResolvedContext(
        ["converter==2.0.dev"], package_paths=[str(repository)], add_implicit_packages=False
    )
    assert [pkg.name for pkg in ctx.resolved_packages] == ["sdk_python", "converter"]
    env = ctx.get_environ(parent_environ={})
    assert Path(env["OUTPUT_DIR"]) == folder / "output" / "2"
    assert env["STATUS"] == "ready-3.9.0"


def test_unselected_hooks_and_variant_priority(repository):
    for version, body in (
        ("1", "def commands():\n    raise RuntimeError('must not run')"),
        ("2", "variants = [['sdk_python-3.9'], ['sdk_python-3.11']]"),
    ):
        folder = repository / "viewer" / version
        folder.mkdir(parents=True)
        (folder / "package.py").write_text(
            f"name = 'viewer'\nversion = '{version}'\n{body}\n", encoding="utf-8"
        )
    ctx = ResolvedContext(
        ["viewer==2"], package_paths=[str(repository)], add_implicit_packages=False
    )
    viewer = ctx.get_resolved_package("viewer")
    assert viewer.index == 1
    assert viewer.qualified_package_name == "viewer-2"
    assert Path(viewer.base) == repository / "viewer" / "2"
    assert Path(viewer.root) == Path(viewer.base) / "sdk_python-3.11"
    assert ctx.resolved_packages[0].index is None
    env = ctx.get_environ(parent_environ={})
    assert Path(env["REZ_VIEWER_BASE"]) == repository / "viewer" / "2"
    assert Path(env["REZ_VIEWER_ROOT"]) == repository / "viewer" / "2" / "sdk_python-3.11"


def test_default_architecture_and_system_path_switch(repository):
    import platform

    from rez.system import system

    if sys.platform == "win32":
        assert system.arch == platform.machine()
    folder = repository / "arch" / system.arch
    folder.mkdir(parents=True)
    (folder / "package.py").write_text(
        f"name = 'arch'\nversion = '{system.arch}'\n", encoding="utf-8"
    )
    ctx = ResolvedContext(["sdk_app", "arch"], package_paths=[str(repository)])
    assert str(ctx.get_resolved_package("arch").version) == system.arch
    assert ctx.append_sys_path
    ctx.append_sys_path = False
    env = ctx.get_environ(parent_environ={})
    assert Path(env["PATH"].split(os.pathsep)[0]) == repository / "sdk_app" / "1.0" / "bin"
    assert env["REZ_USED_REQUESTED_TIMESTAMP"] == "0"
    assert env["REZ_ARCH_MAJOR_VERSION"] == system.arch


@pytest.mark.parametrize(
    ("spec", "expected"),
    [
        ("3.9|3.11", ["3.9", "3.9.1", "3.11.7"]),
        ("3.7..3.14", ["3.7.1", "3.9", "3.9.1", "3.11.7", "3.14"]),
        ("3.7+<3.14", ["3.7.1", "3.9", "3.9.1", "3.11.7"]),
        ("==3.9", ["3.9"]),
        ("3.9..3.9", ["3.9"]),
        ("3.9|3.11..3.14", ["3.9", "3.9.1", "3.11.7", "3.14"]),
    ],
)
def test_rez_range_membership(spec, expected):
    versions = ["3", "3.7.1", "3.9", "3.9.1", "3.11.7", "3.14", "3.14.4"]
    query = VersionRange(spec)
    assert [v for v in versions if Version(v) in query] == expected


def test_range_requests_select_the_same_release(repository):
    options = {"package_paths": [str(repository)], "add_implicit_packages": False}
    for request, expected in [
        ("sdk_python-3.9|3.11", "3.11.0"),
        ("sdk_python-3.9..3.11", "3.9.0"),
        ("sdk_python-3.9..3.11.0", "3.11.0"),
    ]:
        context = ResolvedContext([request], **options)
        assert str(context.get_resolved_package("sdk_python").version) == expected


def test_upstream_constructor_and_dependency_selection(repository):
    ctx = ResolvedContext(
        package_requests=iter(["sdk_app", "sdk_python<3.10"]),
        package_paths=[str(repository)],
        add_implicit_packages=False,
    )
    assert ctx.success
    assert str(ctx.get_resolved_package("sdk_python").version) == "3.9.0"
    assert ctx.get_resolved_package("absent") is None
    assert [request.name for request in ctx.requested_packages()] == ["sdk_app", "sdk_python"]
    env = ctx.get_environ(parent_environ={})
    assert Path(env["SDK_ROOT"]) == repository / "sdk_app" / "1.0"
    assert Path(env["REZ_SDK_PYTHON_ROOT"]) == repository / "sdk_python" / "3.9.0"


def test_default_host_requests_do_not_require_installed_system_packages(repository):
    ctx = ResolvedContext(["sdk_app"], package_paths=[str(repository)])
    assert ctx.success
    assert str(ctx.get_resolved_package("sdk_python").version) == "3.11.0"


def test_bound_python_post_commands_use_the_installed_directory(repository):
    root = repository / "sdk_interpreter" / "1.0"
    library = root / "python" / "lib"
    library.mkdir(parents=True)
    (root / "package.py").write_text(
        """name = "sdk_interpreter"
version = "1.0"
def post_commands():
    import os
    path = os.path.join(this.root, "python")
    for dirname in os.listdir(path):
        path_ = os.path.join(path, dirname)
        env.PYTHONPATH.append(path_)
""",
        encoding="utf-8",
    )
    ctx = ResolvedContext(
        ["sdk_interpreter"], package_paths=[str(repository)], add_implicit_packages=False
    )
    env = ctx.get_environ(parent_environ={})
    assert library in [Path(value) for value in env["PYTHONPATH"].split(os.pathsep)]


def test_which_uses_context_even_with_an_explicit_parent(repository):
    folder = repository / "sdk_app" / "1.0" / "bin"
    folder.mkdir()
    binary = folder / ("sdk_tool.exe" if sys.platform == "win32" else "sdk_tool")
    binary.write_bytes(b"")
    binary.chmod(0o755)
    ctx = ResolvedContext(["sdk_app"], package_paths=[str(repository)], add_implicit_packages=False)
    assert Path(ctx.which(binary.name, parent_environ={})) == binary
    assert ctx.which("sdk_missing_program", parent_environ={}) is None
    assert os.environ.get("SDK_ROOT") != str(folder.parent)


def test_patch_switches_versions_without_changing_the_active_context(repository):
    options = {"package_paths": [str(repository)], "add_implicit_packages": False}
    ctx = ResolvedContext(["sdk_app", "sdk_python-3.9"], **options)
    patched = ctx.get_patched_request(["sdk_python-3.11"])
    assert [str(r) for r in patched] == ["sdk_app", "sdk_python-3.11"]
    assert (
        str(ResolvedContext(patched, **options).get_resolved_package("sdk_python").version)
        == "3.11.0"
    )
    assert str(ctx.get_resolved_package("sdk_python").version) == "3.9.0"
    assert [str(r) for r in ctx.get_patched_request(["^sdk_python"])] == ["sdk_app"]
    assert [str(r) for r in ctx.get_patched_request(package_subtractions=["sdk_app"])] == [
        "sdk_python-3.9"
    ]
    assert [str(r) for r in ctx.get_patched_request(["!sdk_python-3.11"])] == [
        "sdk_app",
        "sdk_python-3.9",
        "!sdk_python-3.11",
    ]
    assert {str(r) for r in ctx.get_patched_request(strict=True)} == {
        "sdk_app-1.0",
        "sdk_python-3.9.0",
    }
    assert {str(r) for r in ctx.get_patched_request([], rank=3)} == {
        "sdk_app",
        "sdk_python-3.9",
        "~sdk_python<3.9_",
    }
    # Feed a generated limiter back to the resolver. It must keep 3.9.x
    # eligible while excluding 3.11.x, even with no other version request.
    limiter = next(r for r in ctx.get_patched_request([], rank=3) if str(r).startswith("~"))
    limited = ResolvedContext(["sdk_app", limiter], **options)
    assert str(limited.get_resolved_package("sdk_python").version) == "3.9.0"
