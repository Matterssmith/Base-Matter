#!/usr/bin/env python3
"""Export bounded maintenance status, never a raw log, token or session.
Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
"""
import argparse
import json
import os
from pathlib import Path
import re
import stat
import tempfile
import time

PHASES = {"PREFLIGHT", "FETCH", "BUILD", "SNAPSHOT", "STAGE", "VERIFIED"}
SHA = re.compile(r"[0-9a-f]{40}\Z")
RUST_ERROR = re.compile(r"(?m)^\s*error\[(E[0-9]{4})\]:")
FAILED_TEST = re.compile(r"(?m)^test ([A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*){0,8}) \.\.\. FAILED\s*$")
SPOOL = Path("/var/spool/matter-vault-diagnostics")
LIMIT = 2 * 1024 * 1024


def private_dir(path, mode):
    meta = path.lstat()
    if (not path.is_absolute() or path.resolve() != path or not stat.S_ISDIR(meta.st_mode)
            or meta.st_uid != os.getuid() or stat.S_IMODE(meta.st_mode) != mode):
        raise ValueError("unsafe_diagnostics_directory")


def read_private(path, limit, tail=False):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as stream:
        meta = os.fstat(stream.fileno())
        if (not stat.S_ISREG(meta.st_mode) or meta.st_uid != os.getuid() or meta.st_nlink != 1
                or meta.st_mode & 0o077):
            raise ValueError("unsafe_diagnostics_source")
        if tail:
            stream.seek(max(0, meta.st_size - limit))
        elif meta.st_size > limit:
            raise ValueError("oversized_diagnostics_source")
        return stream.read(limit)


def revision(value):
    return value if SHA.fullmatch(value) else None


def make_report(recovery, phase, code, candidate):
    private_dir(recovery, 0o700)
    if phase not in PHASES or not 0 <= code <= 255 or (phase == "VERIFIED") != (code == 0):
        raise ValueError("invalid_diagnostics_status")
    candidate = revision(candidate)
    if phase == "VERIFIED" and candidate is None:
        raise ValueError("missing_verified_revision")
    try:
        active = revision(read_private(recovery / "last-good", 80).decode("ascii").strip())
    except (OSError, ValueError, UnicodeError):
        active = None
    text = ""
    if phase in {"BUILD", "SNAPSHOT"}:
        try:
            text = read_private(recovery / "update.log", LIMIT, tail=True).decode("utf-8", "replace")
        except (OSError, ValueError):
            pass
    # Only anchored, structured Rust diagnostic codes and Rust test identifiers.
    # Never include arbitrary message text, output paths, JIDs or credential fields.
    return dict(schema=1, phase=phase, exit_code=code, candidate=candidate, active=active,
                timestamp=int(time.time()),
                rust_errors=sorted(set(RUST_ERROR.findall(text)))[:20],
                failed_tests=sorted({name for name in FAILED_TEST.findall(text) if len(name) <= 96})[:20])


def write_report(directory, name, report, mode):
    data = (json.dumps(report, sort_keys=True, separators=(",", ":")) + "\n").encode()
    fd, temp = tempfile.mkstemp(prefix=".report-", dir=directory)
    try:
        with os.fdopen(fd, "wb") as stream:
            os.fchmod(stream.fileno(), mode)
            stream.write(data)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temp, directory / name)
    finally:
        try:
            os.unlink(temp)
        except FileNotFoundError:
            pass


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--recovery", type=Path, required=True)
    parser.add_argument("--phase", required=True)
    parser.add_argument("--code", type=int, required=True)
    parser.add_argument("--candidate", default="")
    args = parser.parse_args()
    try:
        report = make_report(args.recovery, args.phase, args.code, args.candidate)
        write_report(args.recovery, "diagnostic-status.json", report, 0o600)
        if SPOOL.exists():
            private_dir(SPOOL, 0o2750)
            write_report(SPOOL, "report.json", report, 0o640)
    except (OSError, ValueError):
        parser.error("diagnostic_status_not_exported")


if __name__ == "__main__":
    main()
