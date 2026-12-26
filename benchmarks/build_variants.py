"""Time real local variant builds, including solving and child process startup."""

from __future__ import annotations

import argparse
import os
import statistics
import subprocess
import tempfile
import time
from pathlib import Path


def measure(binary: Path, variants: int) -> float:
    with tempfile.TemporaryDirectory(prefix="rez-variants-") as folder:
        root = Path(folder)
        repo = root / "packages"
        requests = []
        for i in range(1, variants + 1):
            package = repo / "compiler" / str(i)
            package.mkdir(parents=True)
            (package / "package.py").write_text(
                f"name = 'compiler'\nversion = '{i}'\n", encoding="utf-8"
            )
            requests.append([f"compiler-{i}"])
        (root / "package.py").write_text(
            f"""name = 'variant_benchmark'
version = '1.0'
variants = {requests!r}
build_system = 'custom'
build_command = 'echo ok > variant-built.txt'
""",
            encoding="utf-8",
        )
        env = {k: v for k, v in os.environ.items() if not k.upper().startswith("REZ_")}
        env.update(
            REZ_PACKAGES_PATH=str(repo), REZ_LOCAL_PACKAGES_PATH=str(root / "installed")
        )
        start = time.perf_counter()
        result = subprocess.run(
            [binary, "build", "--skip-tests", "."],
            check=False,
            cwd=root,
            env=env,
            capture_output=True,
            timeout=180,
        )
        elapsed_ms = (time.perf_counter() - start) * 1000
        if result.returncode:
            raise RuntimeError(
                (result.stdout + result.stderr).decode("utf-8", errors="replace")
            )
        markers = list(root.rglob("variant-built.txt"))
        if len(markers) != variants or not all(
            p.read_text().strip() == "ok" for p in markers
        ):
            raise RuntimeError(
                f"Expected {variants} completed variants, found {len(markers)}"
            )
        return elapsed_ms


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", nargs="+", type=Path)
    parser.add_argument("--variants", type=int, default=8)
    parser.add_argument("--samples", type=int, default=9)
    args = parser.parse_args()
    if args.variants <= 0 or args.samples <= 0:
        parser.error("variants and samples must be positive")
    results = {binary.resolve(strict=True): [] for binary in args.binaries}
    for sample in range(args.samples + 1):
        for binary in list(results)[:: -1 if sample % 2 else 1]:
            elapsed = measure(binary, args.variants)
            if sample:
                results[binary].append(elapsed)
    for binary, times in results.items():
        print(
            f"{binary} variants={args.variants} samples={len(times)} median_ms={statistics.median(times):.2f}"
        )


if __name__ == "__main__":
    main()
