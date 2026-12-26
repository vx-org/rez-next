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
