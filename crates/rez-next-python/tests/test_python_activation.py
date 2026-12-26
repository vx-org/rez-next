"""Selected, explicitly trusted package hooks use the shared native runtime."""

import os
import sys

import pytest
from rez_next.runtime import Session


def define(repo, name, body, version="1"):
    folder = repo / name / version
    folder.mkdir(parents=True, exist_ok=True)
    definition = folder / "package.py"
    definition.write_text(f"name = {name!r}\nversion = {version!r}\n{body}\n", encoding="utf-8")
    return definition


def test_discovery_and_solve_do_not_invoke_unselected_hooks(tmp_path, monkeypatch):
    monkeypatch.delenv("REZ_NEXT_TRUSTED_PYTHON", raising=False)
    define(tmp_path, "engine", "def commands():\n    raise RuntimeError('unselected')")
    define(tmp_path, "engine", "def commands():\n    env.MODE = 'ok'", "2")
    session = Session([tmp_path], parent={"REZ_NEXT_TRUSTED_PYTHON": sys.executable})
    assert session.versions("engine") == ["2", "1"]
    assert session.resolve(["engine==2"])["environment"]["MODE"] == "ok"
    with pytest.raises(RuntimeError, match="Unsupported Python"):
        session.resolve(["engine==1"])


def test_hooks_can_query_dependencies_without_activating_them(tmp_path, monkeypatch):
    monkeypatch.setenv("REZ_NEXT_TRUSTED_PYTHON", sys.executable)
    define(tmp_path, "catalog", "def commands():\n    stop('unexpected activation')", "4.2")
    define(
        tmp_path,
        "reader",
        """def commands():
    from rez.resolved_context import ResolvedContext
    def version_for(name):
        child = ResolvedContext([name])
        return str(child.get_resolved_package(name).version)
    env.CATALOG_VERSION = version_for("catalog")
    env.SEARCH.append("O'Brien")
    env.SEARCH.append("two words")
""",
    )
    session = Session([tmp_path])
    snapshot = session.resolve(["reader"])
    with pytest.raises(RuntimeError, match="unexpected activation"):
        session.resolve(["catalog"])
    assert [item["name"] for item in snapshot["packages"]] == ["reader"]
    assert snapshot["environment"]["CATALOG_VERSION"] == "4.2"
    assert snapshot["environment"]["SEARCH"].split(os.pathsep) == ["O'Brien", "two words"]


def test_includes_use_package_base_and_support_permission_fallback(tmp_path, monkeypatch):
    monkeypatch.delenv("REZ_NEXT_TRUSTED_PYTHON", raising=False)
    define(tmp_path, "format", "")
    definition = define(
        tmp_path,
        "writer",
        """variants = [["format"]]
@include("labels")
def pre_commands():
    import os
    try:
        with open(os.path.join(this.base, "output"), "w") as stream:
            stream.write("unexpected")
    except PermissionError:
        env.LABEL = labels.make_label(str(this.version))
""",
    )
    folder = definition.parent / ".rez" / "include"
    folder.mkdir(parents=True)
    (folder / "labels.py").write_text(
        "def make_label(v): return 'edition ' + v\n", encoding="utf-8"
    )
    session = Session([tmp_path])
    assert session.versions("writer") == ["1"]
    with pytest.raises(RuntimeError, match="Unsupported Python pre_commands"):
        session.resolve(["writer"])
    monkeypatch.setenv("REZ_NEXT_TRUSTED_PYTHON", sys.executable)
    snapshot = session.resolve(["writer"])
    assert snapshot["environment"]["LABEL"] == "edition 1"
    assert not (definition.parent / "output").exists()


def test_changed_hook_must_be_resolved_again(tmp_path, monkeypatch):
    monkeypatch.setenv("REZ_NEXT_TRUSTED_PYTHON", sys.executable)
    body = "def commands():\n    for x in ['first']:\n        env.ITEM = x"
    definition = define(tmp_path, "items", body)
    session = Session([tmp_path])
    assert session.versions("items") == ["1"]
    definition.write_text(definition.read_text().replace("first", "second"), encoding="utf-8")
    with pytest.raises(RuntimeError, match="changed after resolution"):
        session.resolve(["items"])
    session.refresh()
    assert session.resolve(["items"])["environment"]["ITEM"] == "second"


def test_hook_stop_and_exceptions_never_return_partial_success(tmp_path, monkeypatch):
    monkeypatch.setenv("REZ_NEXT_TRUSTED_PYTHON", sys.executable)
    define(
        tmp_path,
        "asset",
        """def commands():
    try:
        env.PARTIAL = "1"
        raise FileNotFoundError()
    except OSError:
        stop("resource missing")
""",
    )
    define(tmp_path, "broken", "def commands():\n    raise ValueError('private input')")
    session = Session([tmp_path])
    with pytest.raises(RuntimeError, match="resource missing"):
        session.resolve(["asset"])
    with pytest.raises(RuntimeError, match="ValueError") as exc:
        session.resolve(["broken"])
    assert "private input" not in str(exc.value)


def test_untrusted_relative_interpreter_is_rejected(tmp_path, monkeypatch):
    define(tmp_path, "testapp", "def commands():\n    raise RuntimeError()")
    monkeypatch.setenv("REZ_NEXT_TRUSTED_PYTHON", "python")
    with pytest.raises(RuntimeError, match="absolute path"):
        Session([tmp_path]).resolve(["testapp"])
