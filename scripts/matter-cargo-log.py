#!/usr/bin/env python3
"""Keep Cargo progress visible; route compiler diagnostics to a private log.
Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
"""
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import threading

STATUS = re.compile(rb"^\s*(?:Compiling|Checking|Downloading|Downloaded|Updating|Fresh|Finished|Blocking|Running|Building|Locking|Adding|Removing|Documenting|Packaging|Verifying)\b")
ANSI = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]")
EVENTS = {"compiler-artifact", "build-script-executed", "build-finished"}


def private_log(root, filename):
    target = root / "target"
    directory = target / "baileys-logs"
    for path in (target, directory):
        if path.is_symlink():
            raise OSError(f"unsafe log directory: {path}")
        path.mkdir(mode=0o700, exist_ok=True)
        if not path.is_dir() or path.is_symlink():
            raise OSError(f"unsafe log directory: {path}")
    info = directory.stat()
    if info.st_uid != os.getuid() or stat.S_IMODE(info.st_mode) != 0o700:
        raise OSError(f"log directory must belong to the current user and have mode 700: {directory}")
    path = directory / filename
    fd = os.open(path, os.O_WRONLY | os.O_APPEND | os.O_CREAT | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
    info = os.fstat(fd)
    if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_nlink != 1:
        os.close(fd)
        raise OSError("unsafe diagnostics log")
    os.fchmod(fd, 0o600)
    return path, os.fdopen(fd, "ab", buffering=0)


def sdk_diagnostic(event, root):
    """Only diagnostics attributed by Cargo to the upstream baileys-rs package."""
    package = event.get("package_id")
    manifest = event.get("manifest_path")
    if not isinstance(package, str) or not isinstance(manifest, str):
        return False
    if Path(manifest).resolve() == root / "target/baileys-code-only/sdk/Cargo.toml":
        # Cargo's modern path IDs use either #name@version or #version.
        fragment = package.rpartition("#")[2]
        return package.startswith("baileys-rs ") or (
            package.startswith("path+file://") and
            (fragment.startswith("baileys-rs@") or re.fullmatch(r"\d+\.\d+\.\d+(?:[-+][\w.+-]+)?", fragment))
        )
    # Direct git dependency (non-overlay check/build): match the exact repo and
    # Cargo's package name, not a substring such as matter-baileys-rust.
    origin = re.match(r"^git\+https://github\.com/LuferOS/Baileys-Rust(?:\.git)?(?:\?[^#]*)?#", package)
    if origin:
        fragment = package.rpartition("#")[2]
        target = event.get("target", {})
        return fragment.startswith("baileys-rs@") or (
            isinstance(target, dict) and target.get("name") in ("baileys_rs", "baileys-rs")
            and re.fullmatch(r"\d+\.\d+\.\d+(?:[-+][\w.+-]+)?", fragment)
        )
    return re.fullmatch(r"baileys-rs [^ ]+ \(https://github\.com/LuferOS/Baileys-Rust(?:\.git)?(?:[?#][^)]*)?\)", package) is not None


def run(args):
    root = Path(__file__).resolve().parent.parent
    path, log = private_log(root, "baileys-build.log")
    try:
        sdk_path, sdk_log = private_log(root, "baileys-sdk.log")
    except OSError:
        log.close()
        raise
    lock = threading.Lock()
    counts = {"warning": 0, "error": 0}
    failures = []

    def record(data):
        with lock:
            log.write(data)

    def diagnostic(event):
        message = event["message"]
        level = message.get("level", "")
        if level in counts:
            counts[level] += 1
        rendered = message.get("rendered") or f"{level}: {message.get('message', '')}"
        data = rendered.rstrip().encode("utf-8", "replace") + b"\n\n"
        record(data)
        if sdk_diagnostic(event, root) and level in ("warning", "error", "failure-note"):
            # Strip local checkout and home paths from the shareable copy.
            sdk_root = str(Path(event["manifest_path"]).parent)
            clean = rendered.replace(sdk_root, "baileys-rs").replace(str(root), "<project>")
            home = str(Path.home())
            if home != "/":
                clean = clean.replace(home, "<home>")
            sdk_log.write(clean.rstrip().encode("utf-8", "replace") + b"\n\n")

    with log, sdk_log:
        record(b"\n--- Cargo " + args[0].encode("utf-8", "replace") + b" ---\n")
        print(f"MATTER_BAILEYS_LOG={path}", flush=True)
        print(f"MATTER_BAILEYS_SDK_LOG={sdk_path}", flush=True)
        env = os.environ.copy()
        env["CARGO_TERM_COLOR"] = "never"
        # Cargo normally detects a piped stderr as non-interactive.
        if sys.stderr.isatty() and "CARGO_TERM_PROGRESS_WHEN" not in env:
            env["CARGO_TERM_PROGRESS_WHEN"] = "always"
            try:
                env.setdefault("CARGO_TERM_PROGRESS_WIDTH", str(os.get_terminal_size(sys.stderr.fileno()).columns))
            except OSError:
                env.setdefault("CARGO_TERM_PROGRESS_WIDTH", "80")
        proc = subprocess.Popen(["cargo", *args, "--message-format=json"], stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, env=env)

        def stderr_worker():
            # Cargo's own status/progress stays visible. Its non-status output,
            # including dependency/network errors and warning summaries, is logged.
            try:
                pending = bytearray()
                while True:
                    chunk = proc.stderr.read1(8192)
                    if not chunk:
                        break
                    for byte in chunk:
                        if byte in (10, 13):
                            line = bytes(pending)
                            pending.clear()
                            if STATUS.match(ANSI.sub(b"", line)):
                                sys.stderr.buffer.write(line + bytes([byte]))
                                sys.stderr.buffer.flush()
                            elif line.strip():
                                record(line + b"\n")
                        else:
                            pending.append(byte)
                if pending:
                    record(bytes(pending) + b"\n")
            except Exception as exc:
                failures.append(exc)
                proc.terminate()

        worker = threading.Thread(target=stderr_worker)
        worker.start()
        try:
            for line in proc.stdout:
                try:
                    event = json.loads(line)
                except (ValueError, UnicodeError):
                    event = None
                if isinstance(event, dict) and event.get("reason") == "compiler-message" and isinstance(event.get("message"), dict):
                    diagnostic(event)
                elif isinstance(event, dict) and event.get("reason") in EVENTS:
                    continue
                else:
                    # Retain test output and other non-Cargo JSON verbatim.
                    sys.stdout.buffer.write(line)
                    sys.stdout.buffer.flush()
                    record(line)
            status = proc.wait()
        except BaseException:
            if proc.poll() is None:
                proc.terminate()
            proc.wait()
            raise
        finally:
            worker.join()
            proc.stdout.close()
            proc.stderr.close()
        if failures:
            raise OSError(f"diagnostic capture failed: {failures[0]}")
        record(f"\nexit={status} warnings={counts['warning']} errors={counts['error']}\n".encode())
        print(f"MATTER_BAILEYS_BUILD={'OK' if status == 0 else 'FAILED'} "
              f"WARN={counts['warning']} ERROR={counts['error']} LOG={path}", flush=True)
        return status if status >= 0 else 128 - status


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit("Cargo arguments required")
    try:
        sys.exit(run(sys.argv[1:]))
    except (OSError, ValueError) as exc:
        print(f"MATTER_BAILEYS_LOG_ERROR={exc}", file=sys.stderr)
        sys.exit(1)
