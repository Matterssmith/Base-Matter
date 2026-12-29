"""Offline tests for bounded maintenance metadata."""
import importlib.util
from pathlib import Path
import os
import tempfile
import unittest

spec = importlib.util.spec_from_file_location(
    "matter_diagnostics", Path(__file__).resolve().parents[1] / "scripts" / "matter-vault-diagnostics.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class DiagnosticsTests(unittest.TestCase):
    def test_only_fixed_metadata_leaves_private_log(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            log = root / "update.log"
            log.write_text("error[E0308]: synthetic secret\ntest sample::failure ... FAILED\n"
                           "raw_token=not-for-export\n")
            os.chmod(log, 0o600)
            report = module.make_report(root, "BUILD", 101, "a" * 40)
            self.assertEqual(report["rust_errors"], ["E0308"])
            self.assertEqual(report["failed_tests"], ["sample::failure"])
            self.assertNotIn("not-for-export", str(report))
            self.assertNotIn("synthetic secret", str(report))
            module.write_report(root, "diagnostic-status.json", report, 0o600)
            self.assertEqual((root / "diagnostic-status.json").stat().st_mode & 0o777, 0o600)

    def test_preflight_does_not_read_previous_build(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            report = module.make_report(root, "PREFLIGHT", 1, "")
            self.assertEqual(report["rust_errors"], [])
            self.assertIsNone(report["candidate"])


if __name__ == "__main__":
    unittest.main()
