import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import package_sdks


class PackageSdkToolResolutionTests(unittest.TestCase):
    def test_explicit_host_executable_override_is_used(self):
        with tempfile.NamedTemporaryFile() as executable, patch.dict(
            os.environ,
            {"REZ_NEXT_CMAKE_PATH": executable.name},
            clear=False,
        ):
            self.assertEqual(
                package_sdks.resolve_host_executable("cmake"), executable.name
            )

    def test_missing_host_executable_override_is_reported(self):
        missing = Path(tempfile.gettempdir()) / "rez-next-missing-cmake.exe"
        with patch.dict(
            os.environ,
            {"REZ_NEXT_CMAKE_PATH": str(missing)},
            clear=False,
        ), self.assertRaisesRegex(RuntimeError, "override does not point to a file"):
            package_sdks.resolve_host_executable("cmake")
