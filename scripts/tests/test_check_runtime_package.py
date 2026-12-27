"""Trust-boundary checks for the packaged SDK manifest."""

import importlib.util
import io
import tarfile
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "check_runtime_package",
    Path(__file__).resolve().parents[1] / "check_runtime_package.py",
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class RuntimePackageContract(unittest.TestCase):
    def test_stage_selects_transitive_local_dependencies_once(self):
        def package(name, edges):
            return {"id": name, "name": name, "version": "0.4.0", "dependencies": edges}

        metadata = {
            "workspace_members": [module.SDK, "core", "config", "unrelated"],
            "packages": [
                package(module.SDK, [{"name": "core", "path": "/repo/core"}]),
                package(
                    "core",
                    [
                        {
                            "name": "config",
                            "path": "/repo/config",
                            "target": "cfg(windows)",
                        },
                        {"name": "unrelated", "source": "registry"},
                    ],
                ),
                package(
                    "config", [{"name": "core", "path": "/repo/core", "kind": "dev"}]
                ),
                package("unrelated", []),
            ],
        }
        self.assertEqual(
            module.runtime_packages(metadata),
            [("config", "0.4.0"), ("core", "0.4.0"), (module.SDK, "0.4.0")],
        )

    def test_validate_the_archive_even_if_an_older_extraction_is_present(self):
        with tempfile.TemporaryDirectory() as tmp:
            packages = Path(tmp)
            (packages / "sdk-1.0").mkdir()
            (packages / "sdk-1.0/Cargo.toml").write_text(
                "[dependencies]\n", encoding="utf-8"
            )
            for name, dependencies, expected in [
                ("sdk", 'serde = "1"', None),
                ("sdk", 'core = { path = "../core" }', "must use crates.io"),
                ("other", 'serde = "1"', "Unexpected package identity"),
            ]:
                text = f'[package]\nname="{name}"\nversion="1.0"\n[dependencies]\n{dependencies}\n'
                data = text.encode()
                info = tarfile.TarInfo("sdk-1.0/Cargo.toml")
                info.size = len(data)
                with tarfile.open(packages / "sdk-1.0.crate", "w:gz") as archive:
                    archive.addfile(info, io.BytesIO(data))
                if expected is None:
                    module.validate_archive(packages, "sdk", "1.0")
                else:
                    with self.assertRaisesRegex(ValueError, expected):
                        module.validate_archive(packages, "sdk", "1.0")

    def test_public_registry_dependencies_are_accepted(self):
        module.validate_manifest(
            {
                "dependencies": {"serde": "1", "core": {"version": "0.3"}},
                "target": {"cfg(windows)": {"build-dependencies": {"win": "1"}}},
            }
        )

    def test_non_registry_sources_are_rejected_in_every_dependency_scope(self):
        for table in ("dependencies", "dev-dependencies", "build-dependencies"):
            for source in ("path", "git", "registry", "registry-index"):
                dependency = {table: {"core": {"version": "0.3", source: "fixture"}}}
                for manifest in (dependency, {"target": {"cfg(windows)": dependency}}):
                    with (
                        self.subTest(table=table, source=source, manifest=manifest),
                        self.assertRaisesRegex(ValueError, "must use crates.io"),
                    ):
                        module.validate_manifest(manifest)

    def test_dependency_replacements_are_rejected(self):
        for table in ("patch", "replace"):
            with (
                self.subTest(table=table),
                self.assertRaisesRegex(ValueError, "without replacements"),
            ):
                module.validate_manifest({table: {"core": {"path": "fixture"}}})


if __name__ == "__main__":
    unittest.main()
