"""Run an actual vx-rez-adapter revision against this checkout, without editing it."""

import argparse
import re
import subprocess
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def run(*args, cwd):
    subprocess.run(args, cwd=cwd, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("--rev", default="HEAD", help="local Git revision to verify")
    args = parser.parse_args()
    revision = subprocess.check_output(
        ["git", "rev-parse", "--verify", "--end-of-options", args.rev + "^{commit}"],
        cwd=args.checkout,
        text=True,
    ).strip()
    print(f"Checking vx-rez-adapter {revision}", flush=True)
    with tempfile.TemporaryDirectory(prefix="rez-adapter-") as tmp:
        repo = Path(tmp) / "consumer"
        archive = Path(tmp) / "adapter.zip"
        run(
            "git", "archive", "--format=zip", "-o", archive, revision, cwd=args.checkout
        )
        with zipfile.ZipFile(archive) as source:
            source.extractall(repo)
        manifest = repo / "Cargo.toml"
        runtime = (ROOT / "crates/rez-next-runtime").as_posix()
        updated, count = re.subn(
            r'(?m)^rez-next-runtime\s*=\s*"[^"]+"\s*$',
            lambda _: f"rez-next-runtime = {{ path = '{runtime}' }}\n",
            manifest.read_text(encoding="utf-8"),
        )
        if count != 1:
            raise RuntimeError(
                "Expected exactly one registry dependency on rez-next-runtime"
            )
        manifest.write_text(updated, encoding="utf-8")
        run("vx", "cargo", "test", "--all-features", cwd=repo)


if __name__ == "__main__":
    main()
