#!/usr/bin/env python3
"""Apply and verify the pinned Matter code-only socket overlay."""
# Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
import hashlib
import json
import pathlib
import subprocess
import sys

REV = "b536b0a64073018a2c0c633f5ddb7c585157ee4b"
BLOB = "5bc34ed48a41d95b8b5144151d73b22dd9dffc16"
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
    # Existing installations have exactly the verified socket overlay. Add
    # the pinned Signal and retry fixes only to pristine upstream files.
    expected_files = {REL: (original, expected.encode("utf-8"))}
    overlays = json.loads((pathlib.Path(__file__).resolve().parent / "baileys-signal-retry-overlay.json").read_text())
    for overlay in overlays:
        rel = overlay["path"]
        raw = git("show", "HEAD:" + rel)
        digest = hashlib.sha1(("blob %d" % len(raw)).encode() + b"\0" + raw).hexdigest()
        if digest != overlay["blob"] or rel in expected_files:
            raise SystemExit("Unexpected SDK retry source")
        patched = raw.decode("utf-8")
        for source, replacement in overlay["pairs"]:
            if patched.count(source) != 1:
                raise SystemExit("Retry overlay source mismatch")
            patched = patched.replace(source, replacement, 1)
        expected_files[rel] = (raw, patched.encode("utf-8"))
    # Second stage accepts only the exact verified first-stage output or pristine
    # upstream. Never accept arbitrary local SDK changes.
    previous_retry = {}
    delivery_overlays = json.loads((pathlib.Path(__file__).resolve().parent / "baileys-delivery-overlay.json").read_text())
    for overlay in delivery_overlays:
        rel = overlay["path"]
        if rel not in expected_files or rel == REL or rel in previous_retry:
            raise SystemExit("Unexpected SDK delivery source")
        raw, prior = expected_files[rel]
        digest = hashlib.sha1(("blob %d" % len(raw)).encode() + b"\0" + raw).hexdigest()
        if digest != overlay["blob"]:
            raise SystemExit("Unexpected SDK delivery blob")
        previous_retry[rel] = prior
        patched = prior.decode("utf-8")
        for source, replacement in overlay["pairs"]:
            if patched.count(source) != 1:
                raise SystemExit("Delivery overlay source mismatch")
            patched = patched.replace(source, replacement, 1)
        expected_files[rel] = (raw, patched.encode("utf-8"))
    mode = sys.argv[2]
    status = git("status", "--porcelain", "--untracked-files=all").decode().splitlines()
    expected_status = {" M " + rel for rel in expected_files}
    if mode == "--apply" and status:
        raise SystemExit("SDK checkout must be clean before overlay")
    if not set(status).issubset(expected_status):
        raise SystemExit("Unexpected SDK changes")
    pending = []
    for rel, (raw, patched) in expected_files.items():
        path = root / rel
        if path.is_symlink() or not path.is_file() or path.resolve() != path:
            raise SystemExit("Unsafe SDK overlay file")
        actual = path.read_bytes()
        if actual == patched:
            continue
        allowed = mode == "--apply" and actual == raw
        if mode == "--upgrade":
            allowed = (rel != REL and (actual == raw or actual == previous_retry.get(rel))) or (rel == REL and previous is not None and actual == previous)
        if not allowed:
            raise SystemExit("SDK overlay mismatch: " + rel)
        pending.append((path, patched))
    for path, patched in pending:
        path.write_bytes(patched)
    if set(git("status", "--porcelain", "--untracked-files=all").decode().splitlines()) != expected_status:
        raise SystemExit("Unexpected SDK changes")
    print("MATTER_BAILEYS_SDK=CODE_ONLY_OVERLAY_VERIFIED")
    print("MATTER_BAILEYS_SIGNAL_RETRY_OVERLAY=VERIFIED")
    print("MATTER_BAILEYS_DELIVERY_OVERLAY=VERIFIED")

if __name__ == "__main__":
    main()
