"""rez-next's legacy spellings must coexist with the upstream keywords."""

import pytest
from rez_next import PackageRequirement, ResolvedContext


def test_requirement_round_trip_and_positional_compatibility(tmp_path):
    root = tmp_path / "paint" / "1.0"
    root.mkdir(parents=True)
    (root / "package.py").write_text("name='paint'\nversion='1.0'\n", encoding="utf-8")
    ctx = ResolvedContext(["paint-1"], [str(tmp_path)], False)
    copy = ResolvedContext(
        package_requests=ctx.requested_packages(),
        package_paths=ctx.package_paths,
        add_implicit_packages=False,
    )
    assert copy.requested_packages() == [PackageRequirement("paint-1")]
    assert str(copy.get_resolved_package("paint").version) == "1.0"
    assert ResolvedContext(packages=[], paths=[], add_implicit_packages=False).success


def test_context_rejects_ambiguous_or_invalid_arguments():
    with pytest.raises(TypeError, match="package_requests"):
        ResolvedContext([], package_requests=[])
    with pytest.raises(TypeError, match="package_paths"):
        ResolvedContext([], paths=[], package_paths=[])
    with pytest.raises(TypeError, match="package_requests"):
        ResolvedContext()
    with pytest.raises(TypeError):
        ResolvedContext("python")
    with pytest.raises(TypeError):
        ResolvedContext([42])


def test_which_does_not_search_ambient_path_without_fallback(tmp_path, monkeypatch):
    program = tmp_path / "only_on_host.exe"
    program.write_bytes(b"")
    program.chmod(0o755)
    monkeypatch.setenv("PATH", str(tmp_path))
    ctx = ResolvedContext([], paths=[], add_implicit_packages=False)
    assert ctx.which(program.name, parent_environ={}) is None
    assert ctx.which(program.name, parent_environ={}, fallback=True) == str(program)
