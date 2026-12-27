#!/usr/bin/env python3
"""Check normalized SDK metadata, optionally testing public registry dependencies."""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import tarfile
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SDK = "rez-next-runtime"


def validate_manifest(packaged: dict) -> None:
    if packaged.get("patch") or packaged.get("replace"):
        raise ValueError(
            "Packaged SDK must use registry dependencies without replacements"
        )
    scopes = [packaged, *packaged.get("target", {}).values()]
    for scope in scopes:
        for table in ("dependencies", "dev-dependencies", "build-dependencies"):
            for name, spec in scope.get(table, {}).items():
                if isinstance(spec, dict) and any(
                    key in spec for key in ("path", "git", "registry", "registry-index")
                ):
                    raise ValueError(f"Packaged dependency {name} must use crates.io")


def runtime_packages(metadata: dict) -> list[tuple[str, str]]:
    """Find the SDK's local dependency closure, including target-specific edges."""
    workspace = {
        package["name"]: package
        for package in metadata["packages"]
        if package["id"] in metadata["workspace_members"]
    }
    selected = {}
    pending = [SDK]
    while pending:
        name = pending.pop()
        if name in selected:
            continue
        package = workspace[name]
        selected[name] = package["version"]
        for dependency in package["dependencies"]:
            if dependency.get("path") and dependency["name"] in workspace:
                pending.append(dependency["name"])
    return sorted(selected.items())


def validate_archive(directory: Path, name: str, version: str) -> None:
    """Validate exactly the normalized Cargo.toml in the deliverable archive."""
    stem = f"{name}-{version}"
    with (
        tarfile.open(directory / f"{stem}.crate", "r:gz") as archive,
        archive.extractfile(f"{stem}/Cargo.toml") as stream,
    ):
        manifest = tomllib.load(stream)
    if (manifest["package"]["name"], manifest["package"]["version"]) != (name, version):
        raise ValueError(f"Unexpected package identity in {stem}.crate")
    validate_manifest(manifest)


def stage_workspace(cargo: list[str], metadata: dict) -> None:
    packages = runtime_packages(metadata)
    selection = [arg for name, _ in packages for arg in ("-p", name)]
    # Cargo keys temporary registry sources by registry location and version.
    # Reusing that location after a source edit can select an older extraction
    # of the same pre-release version. Isolate intermediates, while leaving the
    # .crate files in the caller's usual target/package output directory.
    with tempfile.TemporaryDirectory(prefix="rez-verify-") as build:
        subprocess.run(
            [*cargo, "package", "--locked", *selection],
            cwd=ROOT,
            env={**os.environ, "CARGO_BUILD_BUILD_DIR": build},
            check=True,
        )
    directory = Path(metadata["target_directory"]) / "package"
    for name, version in packages:
        validate_archive(directory, name, version)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--metadata-only",
        action="store_true",
        help="Validate a staged workspace package; public registry tests remain a separate gate",
    )
    mode.add_argument(
        "--stage-workspace",
        action="store_true",
        help="Package the runtime and local dependencies in an isolated temporary registry",
    )
    args = parser.parse_args()
    with (ROOT / "rust-toolchain.toml").open("rb") as stream:
        channel = tomllib.load(stream)["toolchain"]["channel"]
    cargo = ["vx", "cargo", f"+{channel}"]
    metadata = json.loads(
        subprocess.check_output(
            [*cargo, "metadata", "--format-version=1", "--no-deps", "--locked"],
            cwd=ROOT,
            text=True,
        )
    )
    if args.stage_workspace:
        stage_workspace(cargo, metadata)
        return 0
    with (ROOT / "crates/rez-next-runtime/Cargo.toml").open("rb") as stream:
        version = tomllib.load(stream)["package"]["version"]
    validate_archive(Path(metadata["target_directory"]) / "package", SDK, version)
    if args.metadata_only:
        return 0
    build = Path(metadata.get("build_directory", metadata["target_directory"]))
    manifest = build / "package" / f"{SDK}-{version}" / "Cargo.toml"
    with manifest.open("rb") as stream:
        validate_manifest(tomllib.load(stream))
    return subprocess.call(
        [*cargo, "test", "--manifest-path", str(manifest), "--tests", "--locked"],
        cwd=ROOT,
    )


if __name__ == "__main__":
    raise SystemExit(main())
