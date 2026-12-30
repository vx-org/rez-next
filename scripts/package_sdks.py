"""Build, stage and smoke-test the host Node-API module and C++17 static SDK."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SDK = ROOT / "sdk"
MANIFEST = SDK / "Cargo.toml"


def run(*args, cwd=ROOT):
    subprocess.run(args, cwd=cwd, check=True)


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def resolve_host_executable(name: str) -> str:
    """Find a host integration executable with a useful Windows fallback."""
    override = os.environ.get(f"REZ_NEXT_{name.upper()}_PATH")
    if override:
        candidate = Path(override)
        if candidate.is_file():
            return str(candidate)
        raise RuntimeError(f"{name} override does not point to a file: {candidate}")

    found = shutil.which(name)
    if found:
        return found

    if sys.platform == "win32":
        roots = []
        local_app_data = os.environ.get("LOCALAPPDATA")
        if local_app_data:
            roots.append(Path(local_app_data) / "Microsoft" / "WinGet" / "Packages")
        roots.extend(
            [
                Path("C:/Program Files/CMake/bin"),
                Path("C:/Program Files (x86)/CMake/bin"),
            ]
        )
        for root in roots:
            if not root.exists():
                continue
            matches = sorted(root.rglob(f"{name}.exe"), reverse=True)
            if matches:
                return str(matches[0])

    raise RuntimeError(
        f"{name} is required for the C++ SDK consumer check. Install CMake/CTest "
        f"or set REZ_NEXT_{name.upper()}_PATH."
    )


def npm(*args, cwd):
    # Resolve npm from the same Node distribution as the integration test.
    # Separate global shims can select an older, incompatible Node runtime.
    node = Path(output("vx", "node@22", "-p", "process.execPath"))
    base = node.parent if node.suffix == ".exe" else node.parent.parent / "lib"
    cli = base / "node_modules/npm/bin/npm-cli.js"
    if not cli.is_file():
        raise RuntimeError(f"Missing npm in the selected Node distribution: {cli}")
    run(node, cli, *args, cwd=cwd)


def package_node(stage, binaries, platform, arch, dest):
    stage.mkdir()
    for name in ("index.cjs", "index.d.ts", "README.md"):
        shutil.copy2(SDK / "node" / name, stage)
    shutil.copy2(ROOT / "LICENSE", stage)
    library = {
        "win32": "rez_next_node.dll",
        "darwin": "librez_next_node.dylib",
        "linux": "librez_next_node.so",
    }[platform]
    shutil.copy2(binaries / library, stage / "rez_next.node")
    manifest = json.loads((SDK / "node/package.json").read_text(encoding="utf-8"))
    manifest.update(os=[platform], cpu=[arch])
    (stage / "package.json").write_text(
        json.dumps(manifest, indent=2), encoding="utf-8"
    )
    # npm receives a minimal staging tree, never the repository or Cargo output.
    npm("pack", "--ignore-scripts", "--silent", cwd=stage)
    archive = next(stage.glob("*.tgz"))
    result = dest / f"{archive.stem}-{platform}-{arch}.tgz"
    shutil.copy2(archive, result)
    return result


def package_cpp(stage, target, binaries, platform, arch, dest, version):
    include = stage / "include"
    (include / "rez_next").mkdir(parents=True)
    (include / "rust").mkdir()
    (stage / "lib/cmake/RezNext").mkdir(parents=True)
    bridge = target / "cxxbridge"
    shutil.copy2(bridge / "rez-next-cpp/src/lib.rs.h", include / "rez_next/runtime.hpp")
    shutil.copy2(SDK / "cpp/include/rez_next/package_cache.hpp", include / "rez_next/package_cache.hpp")
    shutil.copy2(bridge / "rust/cxx.h", include / "rust")
    library = "rez_next_cpp.lib" if platform == "win32" else "librez_next_cpp.a"
    shutil.copy2(binaries / library, stage / "lib")
    shutil.copy2(SDK / "cpp/RezNextConfig.cmake", stage / "lib/cmake/RezNext")
    shutil.copy2(SDK / "cpp/README.md", stage)
    shutil.copy2(ROOT / "LICENSE", stage)
    result = dest / f"rez-next-cpp-{version}-{platform}-{arch}.zip"
    with zipfile.ZipFile(result, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for entry in sorted(stage.rglob("*")):
            if entry.is_file():
                archive.write(entry, entry.relative_to(stage))
    return result


def fixture(repo):
    for name, version, body in (
        ("sdk_python", "3.9.0", ""),
        ("sdk_python", "3.11.0", "description = 'Studio interpreter'"),
        (
            "sdk_app",
            "1.0",
            """requires = ["sdk_python-3"]
optional_requires = ["sdk_optional_tool-1"]
studio_channel = "stable"
studio_priority = 42
studio_enabled = True
studio_tags = ["dcc", "agent"]
studio_limits = {"max_workers": 4}
tools = ["sdk_tool"]
def commands():
    env.SDK_ROOT = "{root}"
    env.PATH.prepend("{root}/bin")
""",
        ),
        (
            "sdk_provider",
            "1.0",
            "provides = [\"sdk_virtual\"]\ntools = [\"sdk_provider_tool\"]",
        ),
    ):
        folder = repo / name / version
        folder.mkdir(parents=True)
        (folder / "package.py").write_text(
            f"name = '{name}'\nversion = '{version}'\n{body}\n", encoding="utf-8"
        )


def check_packages(directory, node, cpp):
    consumer = directory / "standalone consumer"
    consumer.mkdir()
    with zipfile.ZipFile(cpp) as archive:
        archive.extractall(consumer / "prefix")
    fixture(consumer / "packages")
    secondary = consumer / "packages-secondary"
    secondary_family = secondary / "sdk_secondary" / "1.0"
    secondary_family.mkdir(parents=True)
    (secondary_family / "package.py").write_text(
        "name = 'sdk_secondary'\nversion = '1.0'\n", encoding="utf-8"
    )
    (consumer / "package.json").write_text('{"private": true}', encoding="utf-8")
    shutil.copy2(SDK / "node/test/consumer.cjs", consumer)
    npm("install", "--ignore-scripts", "--no-audit", "--no-fund", node, cwd=consumer)
    run("vx", "node@22", "consumer.cjs", cwd=consumer)
    cmake = resolve_host_executable("cmake")
    ctest = resolve_host_executable("ctest")
    run(
        cmake,
        "-S",
        SDK / "cpp/test",
        "-B",
        "build",
        "-DCMAKE_BUILD_TYPE=Release",
        f"-DCMAKE_PREFIX_PATH={(consumer / 'prefix').as_posix()}",
        cwd=consumer,
    )
    run(cmake, "--build", "build", "--config", "Release", cwd=consumer)
    run(
        ctest,
        "--test-dir",
        "build",
        "-C",
        "Release",
        "--verbose",
        "--output-on-failure",
        cwd=consumer,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--debug", action="store_true", help="use development binaries")
    parser.add_argument("--out", type=Path, default=ROOT / "dist/sdk")
    parser.add_argument(
        "--check", action="store_true", help="install artifacts and run consumers"
    )
    args = parser.parse_args()
    platform, arch = output(
        "vx", "node@22", "-p", "process.platform+' '+process.arch"
    ).split()
    metadata = json.loads(
        output(
            "vx",
            "cargo",
            "metadata",
            "--manifest-path",
            MANIFEST,
            "--format-version",
            "1",
            "--locked",
            "--no-deps",
        )
    )
    versions = {p["name"]: p["version"] for p in metadata["packages"]}
    version = versions["rez-next-cpp"]
    npm_version = json.loads((SDK / "node/package.json").read_text(encoding="utf-8"))[
        "version"
    ]
    if versions["rez-next-node"] != npm_version or version != npm_version:
        raise RuntimeError("Native SDK workspace and npm versions must match")
    target = Path(metadata["target_directory"])
    binaries = target / ("debug" if args.debug else "release")
    run(
        "vx",
        "cargo",
        "build",
        "--manifest-path",
        MANIFEST,
        "--locked",
        "--workspace",
        *([] if args.debug else ["--release"]),
    )
    dest = args.out.resolve()
    dest.mkdir(parents=True, exist_ok=True)
    # Keep large link intermediates on the build volume. Only the final
    # compressed files need to be staged next to their atomic destinations.
    with (
        tempfile.TemporaryDirectory(prefix="rez-sdk-", dir=target) as directory,
        tempfile.TemporaryDirectory(prefix=".staging-", dir=dest) as staging,
    ):
        work = Path(directory)
        node = package_node(work / "node", binaries, platform, arch, Path(staging))
        cpp = package_cpp(
            work / "cpp", target, binaries, platform, arch, Path(staging), version
        )
        if args.check:
            check_packages(work, node, cpp)
        node = node.replace(dest / node.name)
        cpp = cpp.replace(dest / cpp.name)
    print(node, cpp, sep="\n")


if __name__ == "__main__":
    main()
