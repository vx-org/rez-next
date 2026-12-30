from pathlib import Path

import pytest
from rez_next.runtime import Session


def test_trusted_development_version_link(tmp_path):
    source = tmp_path / "source"
    source.mkdir()
    (source / "package.py").write_text("name = 'linked'\nversion = '1'\n", encoding="utf-8")
    repo = tmp_path / "repo"
    (repo / "linked").mkdir(parents=True)
    try:
        (repo / "linked/1").symlink_to(source, target_is_directory=True)
    except OSError as exc:
        if getattr(exc, "winerror", None) == 1314:
            pytest.skip("Creating a directory link requires Windows developer mode")
        raise
    assert Session([repo]).versions("linked") == []
    session = Session([repo], follow_links=True)
    assert session.versions("linked") == ["1"]
    assert session.resolve(["linked"])["environment"]["REZ_LINKED_VERSION"] == "1"


def test_prefix_query_reports_skipped_families_and_preserves_static_headers(tmp_path):
    from rez_next import pip

    for family, text in {
        "incomplete": "name = [",
        "visible": """name = "visible"
version = "1.2"
@late()
def requires():
    return dynamic_requirements()
""",
    }.items():
        folder = tmp_path / family / "1.2"
        folder.mkdir(parents=True)
        (folder / "package.py").write_text(text, encoding="utf-8")
    session = Session([tmp_path])
    assert session.complete("") == ["visible"]
    assert session.skipped_families() == ["incomplete"]
    assert session.versions("visible") == ["1.2"]
    with pytest.raises(RuntimeError):
        session.versions("incomplete")
    with pytest.raises(RuntimeError):
        session.resolve(["visible"])
    (tmp_path / "incomplete/1.2/package.py").write_text("# placeholder\n", encoding="utf-8")
    with pytest.warns(RuntimeWarning, match="dynamic Python requirements"):
        assert pip.get_pip_dependencies("dependency", paths=[str(tmp_path)]) == []
    session.refresh()
    assert session.skipped_families() == []


def test_family_metadata_never_becomes_an_incomplete_environment(tmp_path):
    from rez_next import packages_, pip

    root = tmp_path / "dynamic" / "1"
    root.mkdir(parents=True)
    (root / "package.py").write_text(
        """name = "dynamic"
version = "1"
requires = ["dependency"]
def commands():
    try:
        env.DYNAMIC = find_installation()
    except Exception:
        stop("not installed")
""",
        encoding="utf-8",
    )
    empty = tmp_path / "placeholder" / "1"
    empty.mkdir(parents=True)
    (empty / "package.py").write_text("# unused\n", encoding="utf-8")
    paths = [str(tmp_path)]
    session = Session(paths)
    assert session.versions("dynamic") == ["1"]
    with pytest.raises(RuntimeError, match="Unsupported"):
        session.resolve(["dynamic"])
    families = packages_.iter_package_families(paths=paths)
    assert [f.name for f in families] == ["dynamic"]
    assert families[0].is_metadata_only
    assert families[0].versions == ["1"]
    assert families[0].num_versions == 1
    with pytest.raises(RuntimeError, match="Unsupported"):
        families[0].iter_packages()
    assert pip.get_pip_dependencies("dependency", paths=paths) == ["dynamic"]


def test_session_completes_and_resolves_from_the_same_repository(tmp_path, monkeypatch):
    monkeypatch.setenv("SDK_HOST_ONLY", "must not leak")
    repo = tmp_path / "studio apps"
    for version in ("3.9.0", "3.11.0"):
        root = repo / "sdk_python" / version
        root.mkdir(parents=True)
        (root / "package.py").write_text(
            f"name = 'sdk_python'\nversion = '{version}'\ndescription = 'Interpreter'\n",
            encoding="utf-8",
        )
    app = repo / "sdk_app" / "1.0"
    app.mkdir(parents=True)
    (app / "package.py").write_text(
        """name = "sdk_app"
version = "1.0"
requires = ["sdk_python-3"]
optional_requires = ["sdk_optional_tool-1"]
tools = ["sdk_tool"]
studio_channel = "stable"
studio_priority = 42
studio_enabled = True
studio_tags = ["dcc", "agent"]
studio_limits = {"max_workers": 4}
def commands():
    env.SDK_ROOT = "{root}"
""",
        encoding="utf-8",
    )
    session = Session([repo], parent={"SDK_INPUT": "kept"})
    assert session.complete("~sdk_python-3", 1) == ["~sdk_python-3.11.0"]
    assert session.packages("sdk_p") == [
        {"name": "sdk_python", "versions": ["3.11.0", "3.9.0"], "description": "Interpreter"}
    ]
    result = session.resolve(["sdk_app", "sdk_python<3.10"])
    assert result["environment"]["SDK_INPUT"] == "kept"
    assert "SDK_HOST_ONLY" not in result["environment"]
    assert result["environment"]["REZ_SDK_PYTHON_VERSION"] == "3.9.0"
    assert Path(result["environment"]["SDK_ROOT"]) == app
    assert len(result["packages"]) == 2
    app_result = next(p for p in result["packages"] if p["name"] == "sdk_app")
    assert app_result["tools"] == ["sdk_tool"]
    assert app_result["metadata"]["studio_channel"] == "stable"
    assert app_result["metadata"]["studio_priority"] == 42
    assert app_result["metadata"]["studio_enabled"] is True
    assert app_result["metadata"]["studio_tags"] == ["dcc", "agent"]
    assert app_result["metadata"]["studio_limits"] == {"max_workers": 4}
    assert app_result["metadata"]["optional_requires"] == ["sdk_optional_tool-1"]

    plan = session.resolve_plan(["sdk_app", "sdk_python<3.10"])
    assert plan["schema_version"] == 1
    assert plan["packages"] == result["packages"]
    assert plan["environment_keys"] == sorted(result["environment"].keys())
    assert "environment" not in plan
    assert "must not leak" not in repr(plan)
    assert "'kept'" not in repr(plan)

    profile_b = session.resolve(["sdk_app", "sdk_python>=3.11"])
    assert profile_b["environment"]["REZ_SDK_PYTHON_VERSION"] == "3.11.0"
    import json
    import os
    import subprocess
    import sys

    literal = 'two words & $(literal) "quoted"'
    for env_result, expected_py in ((result, "3.9.0"), (profile_b, "3.11.0")):
        completed = subprocess.run(
            [
                sys.executable,
                "-c",
                "import json, os, sys; print(json.dumps([os.environ.get('SDK_INPUT'), os.environ.get('REZ_SDK_PYTHON_VERSION'), os.environ.get('SDK_HOST_ONLY'), sys.argv[1]]))",
                literal,
            ],
            env=env_result["environment"],
            capture_output=True,
            text=True,
            check=True,
        )
        assert json.loads(completed.stdout) == ["kept", expected_py, None, literal]
    assert os.environ.get("SDK_HOST_ONLY") == "must not leak"

    with pytest.raises(RuntimeError):
        session.resolve(["sdk_python>=3.11", "sdk_python<3.10"])

    (repo / "sdk_python" / ".ignore3.11.0").touch()
    assert session.versions("sdk_python") == ["3.11.0", "3.9.0"]
    session.refresh()
    assert session.versions("sdk_python") == ["3.9.0"]
    with pytest.raises(RuntimeError, match="missing"):
        session.resolve(["sdk_missing"])
    with pytest.raises(ValueError, match="arch"):
        Session([repo], platform="linux")


def test_optional_requires_and_provides_are_compatible_with_python_session(tmp_path):
    provider = tmp_path / "provider" / "1.0"
    provider.mkdir(parents=True)
    (provider / "package.py").write_text(
        "name = 'provider'\nversion = '1.0'\nprovides = ['virtual_tool']\n",
        encoding="utf-8",
    )
    app = tmp_path / "app" / "1.0"
    app.mkdir(parents=True)
    (app / "package.py").write_text(
        "name = 'app'\nversion = '1.0'\noptional_requires = ['missing_tool-1']\n",
        encoding="utf-8",
    )
    secondary = tmp_path / "secondary" / "secondary_app" / "1.0"
    secondary.mkdir(parents=True)
    (secondary / "package.py").write_text(
        "name = 'secondary_app'\nversion = '1.0'\n", encoding="utf-8"
    )

    session = Session([tmp_path, tmp_path / "secondary"])
    optional = session.resolve(["app"])
    assert [package["name"] for package in optional["packages"]] == ["app"]
    virtual = session.resolve(["virtual_tool"])
    assert [package["name"] for package in virtual["packages"]] == ["provider"]
    secondary_result = session.resolve(["secondary_app"])
    assert [package["name"] for package in secondary_result["packages"]] == [
        "secondary_app"
    ]
