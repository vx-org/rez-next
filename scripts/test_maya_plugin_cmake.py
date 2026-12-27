"""Build the Maya CMake example against its repository fake SDK."""

from __future__ import annotations

import os
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXAMPLE = ROOT / "examples" / "maya-plugin-cmake"


def main() -> None:
    cmake = os.environ.get("REZ_NEXT_CMAKE_PATH") or shutil.which("cmake")
    if not cmake:
        raise SystemExit("cmake is required for the Maya example smoke test")

    with tempfile.TemporaryDirectory(prefix="rez-maya-cmake-") as directory:
        build = Path(directory) / "build"
        subprocess.run(
            [
                cmake,
                "-S",
                str(EXAMPLE),
                "-B",
                str(build),
                "-DAURA_VIEW_USE_FAKE_MAYA=ON",
                "-DCMAKE_BUILD_TYPE=Release",
            ],
            check=True,
        )
        subprocess.run([cmake, "--build", str(build), "--config", "Release"], check=True)
        candidates = list(build.rglob("AuraView.*"))
        if not candidates:
            raise SystemExit("Maya plug-in smoke build produced no AuraView artifact")


if __name__ == "__main__":
    main()
