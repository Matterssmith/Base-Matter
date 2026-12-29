#!/usr/bin/env python3
"""Keep only warnings/errors on the console; preserve the build transcript.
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

DIAGNOSTIC = re.compile(rb"^\s*(?:warning|error|fatal)(?:\[[^\]\r\n]+\])?:", re.IGNORECASE)
ANSI = re.compile(rb"\x1b\[[0-?]*[ -/]*[@-~]")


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


def public_test_names(root, candidates):
    """Export only bounded identifiers that occur as functions in tracked source."""
    names = []
    for name in sorted(candidates):
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]{0,95}", name):
            continue
        found = subprocess.run(
            ["git", "-C", str(root), "grep", "-q", "-F", "fn " + name + "(", "HEAD", "--", "src", "tests", "providers"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False,
        )
        if found.returncode == 0:
            names.append(name)
        if len(names) == 3:
            break
    return names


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
    error_codes = set()
    failed_tests = 0
    template_failed = False
    test_candidates = set()
    assertion_failed = False
    test_panicked = False
    failures = []
    eval_manifest = os.environ.get("MATTER_EVAL_ARTIFACTS")
    eval_externs = {}
    eval_native = set()
    eval_dependencies = set()
    eval_target = Path(eval_manifest).parent.resolve() if eval_manifest else None

    def record(data):
        with lock:
            log.write(data)

    def diagnostic(event):
        message = event["message"]
        level = message.get("level", "")
        if level in counts:
            counts[level] += 1
        if level == "error" and isinstance(message.get("code"), dict):
            code = message["code"].get("code")
            if isinstance(code, str) and re.fullmatch(r"E[0-9]{4}", code):
                error_codes.add(code)
        rendered = message.get("rendered") or f"{level}: {message.get('message', '')}"
        data = rendered.rstrip().encode("utf-8", "replace") + b"\n\n"
        record(data)
        if level in ("warning", "error", "failure-note"):
            with lock:
                sys.stderr.buffer.write(data)
                sys.stderr.buffer.flush()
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
        record(f"general={path}\nsdk={sdk_path}\n".encode())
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
            # Preserve all Cargo output privately, including routine status.
            # Only diagnostic lines appear on the terminal.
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
                            record(line + b"\n")
                            if DIAGNOSTIC.match(ANSI.sub(b"", line)):
                                with lock:
                                    sys.stderr.buffer.write(line + b"\n")
                                    sys.stderr.buffer.flush()
                        else:
                            pending.append(byte)
                if pending:
                    line = bytes(pending)
                    record(line + b"\n")
                    if DIAGNOSTIC.match(ANSI.sub(b"", line)):
                        with lock:
                            sys.stderr.buffer.write(line + b"\n")
                            sys.stderr.buffer.flush()
            except Exception as exc:
                failures.append(exc)
                proc.terminate()

        worker = threading.Thread(target=stderr_worker)
        worker.start()
        try:
            for line in proc.stdout:
                # Keep only bounded libtest identifiers and fixed categories.
                # Never export assertion values or panic message text.
                clean = ANSI.sub(b"", line).strip()
                failed = re.fullmatch(rb"test ((?:[A-Za-z_][A-Za-z0-9_]*::){0,8}[A-Za-z_][A-Za-z0-9_]{0,95}) \.\.\. FAILED", clean)
                if failed and len(test_candidates) < 64:
                    test_candidates.add(failed.group(1).decode("ascii").split("::")[-1])
                if clean.startswith(b"assertion ") and clean.endswith(b"failed"):
                    assertion_failed = True
                if re.match(rb"thread '[^'\r\n]{1,200}'(?: \([0-9]+\))? panicked at ", clean):
                    test_panicked = True
                summary = re.fullmatch(rb"test result: FAILED\. [0-9]+ passed; ([0-9]{1,6}) failed; .*", clean)
                if summary:
                    failed_tests = min(999999, failed_tests + int(summary.group(1)))
                if clean == b"test classic_template::tests::maintenance_reports_use_the_compact_matter_design ... FAILED":
                    template_failed = True
                try:
                    event = json.loads(line)
                except (ValueError, UnicodeError):
                    event = None
                if isinstance(event, dict) and event.get("reason") == "compiler-message" and isinstance(event.get("message"), dict):
                    diagnostic(event)
                else:
                    if eval_target is not None and isinstance(event, dict):
                        if event.get("reason") == "compiler-artifact":
                            name = event.get("target", {}).get("name", "").replace("-", "_")
                            for filename in event.get("filenames", []):
                                artifact = Path(filename)
                                if not artifact.is_absolute() or not artifact.is_relative_to(eval_target / "release"):
                                    continue
                                if artifact.suffix not in {".rlib", ".rmeta", ".so"}:
                                    continue
                                if artifact.resolve(strict=True) != artifact or not artifact.is_file():
                                    raise OSError("unsafe Eval compiler artifact")
                                relative = str(artifact.relative_to(eval_target))
                                # Cargo may put hashed link inputs in release/deps or
                                # in per-unit release/build/<crate>/<hash>/out.
                                if artifact.parent != eval_target / "release":
                                    eval_dependencies.add(relative)
                                if artifact.suffix == ".rlib" and name in {"baileys_rs", "matter_baileys_rust", "matter_base", "prost", "tokio", "serde_json"}:
                                    eval_externs[name] = relative
                        elif event.get("reason") == "build-script-executed":
                            for item in event.get("linked_paths", []):
                                kind, sep, value = item.partition("=")
                                candidate = Path(value if sep else kind)
                                if candidate.is_absolute():
                                    candidate = candidate.resolve()
                                    if candidate.is_relative_to(eval_target / "release/build"):
                                        eval_native.add(str(candidate.relative_to(eval_target)))
                    # Retain test output and all other Cargo events privately.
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
        if status != 0:
            if counts["error"]:
                detail = "RUSTC:" + (sorted(error_codes)[0] if error_codes else "NONE")
            elif failed_tests:
                detail = f"TEST:{failed_tests}:" + ("CLASSIC_TEMPLATE" if template_failed else "OTHER")
            else:
                detail = "CARGO"
            print(f"MATTER_CARGO_FAILURE_DETAIL={detail}", file=sys.stderr, flush=True)
            if failed_tests and not counts["error"]:
                names = public_test_names(root, test_candidates)
                cause = "ASSERTION" if assertion_failed else "PANIC" if test_panicked else "UNKNOWN"
                if names:
                    print(f"MATTER_CARGO_FAILURE_CONTEXT=TEST:{cause}:{','.join(names)}",
                          file=sys.stderr, flush=True)
                else:
                    print(f"MATTER_CARGO_FAILURE_CONTEXT=TEST:{cause}:UNKNOWN",
                          file=sys.stderr, flush=True)
            print(f"error: Cargo terminó con código {status}; "
                  f"consulta {path}", file=sys.stderr, flush=True)
        if status == 0 and eval_target is not None:
            sysroot = subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip()
            manifest = Path(eval_manifest)
            required = {"matter_base"} if manifest.name == "EVAL_CORE.json" else {"baileys_rs", "matter_baileys_rust", "prost", "tokio", "serde_json"}
            if not required.issubset(eval_externs):
                raise OSError("Eval artifacts missing: " + ", ".join(sorted(required - eval_externs.keys())))
            if not eval_dependencies:
                raise OSError("Eval transitive link artifacts missing")
            if manifest.is_symlink() or manifest.exists():
                raise OSError("Eval manifest must be freshly generated")
            fd = os.open(manifest, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
            with os.fdopen(fd, "w") as out:
                json.dump({"sysroot": sysroot, "externs": eval_externs, "native": sorted(eval_native), "dependencies": sorted(eval_dependencies)}, out)
                out.write("\n")
        return status if status >= 0 else 128 - status


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit("Cargo arguments required")
    try:
        sys.exit(run(sys.argv[1:]))
    except (OSError, ValueError) as exc:
        print(f"MATTER_BAILEYS_LOG_ERROR={exc}", file=sys.stderr)
        sys.exit(1)
