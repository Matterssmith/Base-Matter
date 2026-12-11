"""Offline ADO launcher admission tests; no WhatsApp or Vault."""
import os
import pathlib
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]

class AdoStandaloneTest(unittest.TestCase):
    def test_alpha_rejects_standalone(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "scripts").mkdir()
            script = root / "scripts/matter-ado-standalone.sh"
            script.write_bytes((ROOT / "scripts/matter-ado-standalone.sh").read_bytes())
            subprocess.run(["git", "init", "-q", "-b", "alpha", str(root)], check=True)
            result = subprocess.run(["bash", str(script), "--build-only"], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("requires ado-standalone branch", result.stderr)

    def test_ado_refuses_wrong_host(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "scripts").mkdir()
            script = root / "scripts/matter-ado-standalone.sh"
            script.write_bytes((ROOT / "scripts/matter-ado-standalone.sh").read_bytes())
            subprocess.run(["git", "init", "-q", "-b", "ado-standalone", str(root)], check=True)
            fake = root / "hostname"
            fake.write_text("#!/bin/sh\nprintf 'idkbot\\n'\n")
            fake.chmod(0o700)
            env = dict(os.environ, PATH=str(root)+":"+os.environ["PATH"])
            result = subprocess.run(["bash", str(script)], env=env, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("requires ado-standalone branch", result.stderr)

if __name__ == "__main__":
    unittest.main()
