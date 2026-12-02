#!/usr/bin/env python3
"""Apply and verify the pinned Matter code-only socket overlay."""
# Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
import hashlib
import json
import pathlib
import subprocess
import sys

REV = "b91d902fddd1eb8856dadc2d64911d700bab4dab"
BLOB = "01ddd4e63ab95a2a71aacb796ac5b6d1298e9757"
REL = "src/Socket/socket.rs"

def main():
    if len(sys.argv) != 3 or sys.argv[2] not in ("--apply", "--check", "--upgrade"):
        raise SystemExit("Usage: patch-baileys-socket.py SDK_DIR --apply|--check|--upgrade")
    root = pathlib.Path(sys.argv[1]).resolve(strict=True)
    def git(*args):
        return subprocess.check_output(["git", "-C", str(root), *args])
    if git("rev-parse", "HEAD").decode().strip() != REV:
        raise SystemExit("Unexpected SDK revision")
    original = git("show", "HEAD:" + REL)
    digest = hashlib.sha1(("blob %d" % len(original)).encode() + b"\0" + original).hexdigest()
    if digest != BLOB:
        raise SystemExit("Unexpected SDK socket source")
    expected = original.decode("utf-8")
    pairs = json.loads((pathlib.Path(__file__).resolve().parent / "baileys-code-only-overlay.json").read_text())
    previous = None
    for source, replacement in pairs:
        if source == '                let _ = self.send_passive_iq(true).await;':
            previous = expected.encode("utf-8")
        if expected.count(source) != 1:
            raise SystemExit("Overlay source mismatch")
        expected = expected.replace(source, replacement, 1)
    if any(marker in expected for marker in ("build_pairing_qr_data", "qr: Some", "QR refs attempts ended")):
        raise SystemExit("QR code path remains")
    path = root / REL
    if path.is_symlink() or not path.is_file() or path.resolve() != path:
        raise SystemExit("Unsafe SDK socket file")
    if sys.argv[2] == "--apply":
        if git("status", "--porcelain", "--untracked-files=all"):
            raise SystemExit("SDK checkout must be clean before overlay")
        path.write_bytes(expected.encode("utf-8"))
    if sys.argv[2] == "--upgrade" and previous is not None and path.read_bytes() == previous:
        if git("status", "--porcelain", "--untracked-files=all").decode().splitlines() != [" M " + REL]:
            raise SystemExit("Unexpected SDK changes before upgrade")
        path.write_bytes(expected.encode("utf-8"))
    if path.read_bytes() != expected.encode("utf-8"):
        raise SystemExit("SDK overlay mismatch")
    status = git("status", "--porcelain", "--untracked-files=all").decode().splitlines()
    if status != [" M " + REL]:
        raise SystemExit("Unexpected SDK changes")
    print("MATTER_BAILEYS_SDK=CODE_ONLY_OVERLAY_VERIFIED")

if __name__ == "__main__":
    main()
