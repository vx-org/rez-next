"""Configure and build the example Maya plug-in through the host CMake."""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parent


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--maya-location", type=Path, default=None)
    parser.add_argument("--build-dir", type=Path, default=ROOT / "build")
    parser.add_argument("--fake-maya", action="store_true")
    args = parser.parse_args()

    cmake = os.environ.get("REZ_NEXT_CMAKE_PATH") or shutil.which("cmake")
    if not cmake:
        raise SystemExit("cmake is required. Resolve cmake-3 through rez-next env first.")

    configure = [
        cmake,
        "-S",
        str(ROOT),
        "-B",
        str(args.build_dir),
        "-DCMAKE_BUILD_TYPE=Release",
    ]
    if args.fake_maya:
        configure.append("-DAURA_VIEW_USE_FAKE_MAYA=ON")
    elif args.maya_location:
        configure.append(f"-DMAYA_LOCATION={args.maya_location}")
    subprocess.run(configure, check=True)
    subprocess.run([cmake, "--build", str(args.build_dir), "--config", "Release"], check=True)


if __name__ == "__main__":
    main()
