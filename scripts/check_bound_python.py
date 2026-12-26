"""Activate a real upstream rez-bind Python package with an installed rez-next wheel."""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from rez_next.runtime import Session


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "rez_bind", type=Path, help="rez-bind from a separate upstream Rez environment"
    )
    args = parser.parse_args()
    binder = args.rez_bind.resolve(strict=True)
    interpreter = Path(sys._base_executable).resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="rez-bind-") as directory:
        repo = Path(directory)
        env = {k: v for k, v in os.environ.items() if not k.upper().startswith("REZ_")}
        env.update(REZ_PACKAGES_PATH=directory, REZ_LOCAL_PACKAGES_PATH=directory)
        for name in ("platform", "arch", "os", "python"):
            options = ["--exe", interpreter] if name == "python" else []
            subprocess.run(
                [binder, "-i", repo, "--no-deps", name, *options],
                cwd=repo,
                env=env,
                check=True,
                timeout=120,
            )
        parent = {}
        if os.name == "nt":
            # The upstream binding creates an extensionless symlink. Windows
            # still needs the base installation for python3XY.dll.
            parent = {
                k: os.environ[k] for k in ("SystemRoot", "WINDIR") if k in os.environ
            }
            parent["PATH"] = os.pathsep.join(
                [str(interpreter.parent), str(interpreter.parent / "DLLs")]
            )
        session = Session([repo], parent=parent)
        context = session.resolve(["python"])
        child_env = context["environment"]
        root = Path(child_env["REZ_PYTHON_ROOT"])
        executable = root / "bin/python"
        if not executable.is_file() or root / "bin" not in map(
            Path, child_env["PATH"].split(os.pathsep)
        ):
            raise RuntimeError(
                "The selected variant does not expose its Python executable"
            )
        if (root / "python").is_dir():
            expected = set((root / "python").iterdir())
            paths = set(map(Path, child_env.get("PYTHONPATH", "").split(os.pathsep)))
            if not expected.issubset(paths):
                raise RuntimeError("An upstream post_commands path was omitted")
        child = subprocess.run(
            [executable, "-c", "import platform; print(platform.python_version())"],
            executable=executable,
            env=child_env,
            cwd=repo,
            capture_output=True,
            text=True,
            timeout=30,
            check=True,
        )
        if child.stdout.strip() != child_env["REZ_PYTHON_VERSION"]:
            raise RuntimeError("Python version differs from the selected package")
        print(f"Verified upstream binding and child Python {child.stdout.strip()}")


if __name__ == "__main__":
    main()
