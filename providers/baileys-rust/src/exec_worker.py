"""Mandatory private Exec service; no host shell or mutable runtime mounts.
Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
"""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile
import tomllib

MIB = 1024 * 1024
LIMIT = 512 * MIB
OPS = {"fetch", "test", "check", "build", "clippy", "tree", "fmt"}
COMPILE_OPS = {"test", "check", "build", "clippy"}
GIT_ENV = {
    "PATH": "/usr/bin:/bin", "HOME": "/nonexistent", "LANG": "C",
    "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
    "GIT_OPTIONAL_LOCKS": "0", "GIT_NO_LAZY_FETCH": "1",
    "GIT_TERMINAL_PROMPT": "0",
}

# Executed exclusively inside bubblewrap. No user text is interpreted as code.
INNER = r'''
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tomllib

op = sys.argv[1]
work = Path("/work")
(work / "src").mkdir()
(work / "home").mkdir()
(work / "cargo").mkdir()
cargo = "/toolchain/bin/cargo"

def call(args, cwd, output=None):
    result = subprocess.run(args, cwd=cwd, stdout=output)
    if result.returncode:
        sys.exit(result.returncode if 0 < result.returncode <= 125 else 1)

if op == "fetch":
    # No project code or project Cargo config participates in networked fetch.
    # The manifest is reduced to a metadata-only crate with the same dependency
    # declarations and package identity. Cargo vendor does not run build scripts.
    project = work / "fetch"
    project.mkdir()
    with tarfile.open("/source.tar", "r:") as archive:
        for name in ("Cargo.toml", "Cargo.lock"):
            item = archive.getmember(name)
            if not item.isfile() or item.size > 1048576:
                raise ValueError("invalid manifest")
            (project / name).write_bytes(archive.extractfile(item).read())
    manifest = tomllib.loads((project / "Cargo.toml").read_text())
    if any(key in manifest for key in ("workspace", "patch", "replace")):
        raise ValueError("unsupported dependency configuration")
    paths = [manifest.get("lib", {}).get("path", "src/lib.rs")]
    paths.extend(entry.get("path", "src/main.rs") for entry in manifest.get("bin", []))
    for name in paths:
        relative = Path(name)
        if relative.is_absolute() or ".." in relative.parts:
            raise ValueError("unsafe target path")
        stub = project / relative
        stub.parent.mkdir(parents=True, exist_ok=True)
        stub.write_text("fn main() {}\n")
    call([cargo, "vendor", "--locked", "--versioned-dirs", "/work/vendor"],
         project, sys.stderr)
    # Only this archive is published to the Matter-specific cache.
    call(["/usr/bin/tar", "-cf", "-", "-C", "/work/vendor", "."], project)
else:
    call(["/usr/bin/tar", "-xf", "/source.tar", "-C", "/work/src"], work)
    project = work / "src"
    if op == "fmt":
        call([cargo, "fmt", "--check"], project)
    else:
        (work / "vendor").mkdir()
        call(["/usr/bin/tar", "-xf", "/vendor.tar", "-C", "/work/vendor"], work)
        args = [cargo, "--config", 'source.crates-io.replace-with="matter-vendor"',
                "--config", 'source.matter-vendor.directory="/work/vendor"',
                op, "--locked", "--offline"]
        if op == "test":
            args.append("--no-fail-fast")
        call(args, project)
'''

def resource_limits_ok(cgroup, status, uid):
    if uid == 0 or not re.search(r"^NoNewPrivs:\s+1\s*$", status, re.M):
        return False
    try:
        quota, period = map(int, (cgroup / "cpu.max").read_text().split())
        return (
            0 < quota * 4 <= period * 3
            and 0 < int((cgroup / "memory.max").read_text()) <= 1536 * MIB
            and int((cgroup / "memory.swap.max").read_text()) == 0
            and 0 < int((cgroup / "pids.max").read_text()) <= 64
        )
    except (OSError, ValueError):
        return False


def isolation_ready():
    try:
        entry = next(line[3:] for line in Path("/proc/self/cgroup").read_text().splitlines()
                     if line.startswith("0::"))
        base = Path("/sys/fs/cgroup").resolve(strict=True)
        group = (base / entry.lstrip("/")).resolve(strict=True)
        return group != base and group.is_relative_to(base) and resource_limits_ok(
            group, Path("/proc/self/status").read_text(), os.getuid()
        ) and os.nice(0) >= 10 and Path("/usr/bin/bwrap").is_file()
    except (OSError, StopIteration, ValueError):
        return False


def locked_registry(data):
    lock = tomllib.loads(data.decode("utf-8"))
    for package in lock["package"]:
        if "source" not in package:
            if package["name"] != "matter-base":
                raise ValueError("unexpected local dependency")
            continue
        if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError("non-registry dependency")
        if not re.fullmatch(r"[0-9a-f]{64}", package.get("checksum", "")):
            raise ValueError("dependency without fixed checksum")
    return hashlib.sha256(data).hexdigest()


def private_dir(path, create=False):
    if create:
        path.mkdir(mode=0o700, exist_ok=True)
    info = path.lstat()
    if not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
        raise ValueError("unsafe private directory")
    return path


def private_file(path):
    info = path.lstat()
    if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid()
            or info.st_nlink != 1 or info.st_mode & 0o077 or info.st_size > LIMIT):
        raise ValueError("unsafe private file")
    return info


def git(root, args, **kwargs):
    return subprocess.run(["/usr/bin/git", "-C", str(root), *args],
                          env=GIT_ENV, check=True, stderr=subprocess.DEVNULL, **kwargs)


def allowed_system_binary(name, binary):
    path = str(binary)
    if name == "gcc":
        return bool(re.fullmatch(r"/usr/bin/(?:[A-Za-z0-9_.+-]+-)?gcc(?:-[0-9]+(?:\.[0-9]+)*)?", path))
    if name == "clang":
        return bool(re.fullmatch(r"/usr/(?:bin|lib/llvm-[0-9]+/bin)/clang(?:-[0-9]+(?:\.[0-9]+)*)?", path))
    if name == "ar":
        return bool(re.fullmatch(r"/usr/bin/(?:[A-Za-z0-9_.+-]+-)?ar", path))
    return False


def system_binary(name):
    # Fixed system paths; never interpret cc, shell aliases or user PATH.
    binary = (Path("/usr/bin") / name).resolve(strict=True)
    if not allowed_system_binary(name, binary):
        raise ValueError("system binary outside permitted compiler tree")
    info = binary.stat()
    if (not stat.S_ISREG(info.st_mode) or info.st_uid != 0
            or info.st_mode & 0o022 or not os.access(binary, os.X_OK)):
        raise ValueError("system binary not trusted")
    return str(binary)


def select_linker():
    for name in ("gcc", "clang"):
        try:
            return system_binary(name)
        except (OSError, ValueError, RuntimeError):
            continue
    raise ValueError("no trusted GCC or Clang installed")


def sandbox(op, archive, toolchain, vendor=None, linker=None, archiver=None):
    args = [
        "/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--disable-userns",
        "--die-with-parent", "--new-session", "--clearenv", "--cap-drop", "ALL",
    ]
    if op == "fetch":
        # Only metadata-only Cargo vendor can use the network; no secrets.
        args += ["--share-net"]
        for file in ("/etc/resolv.conf", "/etc/ssl/certs/ca-certificates.crt",
                     "/etc/nsswitch.conf"):
            args += ["--ro-bind-try", file, file]
    args += [
        "--ro-bind", "/usr/bin", "/usr/bin",
        "--ro-bind", "/usr/lib", "/usr/lib",
        "--ro-bind-try", "/usr/lib64", "/usr/lib64",
        "--ro-bind-try", "/usr/libexec", "/usr/libexec",
        "--ro-bind-try", "/usr/include", "/usr/include",
        "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib",
        "--symlink", "usr/lib64", "/lib64",
        "--proc", "/proc", "--dev", "/dev",
        "--size", str(1024 * MIB), "--tmpfs", "/work",
        "--ro-bind", str(archive), "/source.tar",
        "--ro-bind", str(toolchain), "/toolchain",
        "--setenv", "PATH", "/toolchain/bin:/usr/bin",
        "--setenv", "HOME", "/work/home",
        "--setenv", "CARGO_HOME", "/work/cargo",
        "--setenv", "CARGO_TARGET_DIR", "/work/target",
        "--setenv", "RUSTC", "/toolchain/bin/rustc",
        "--setenv", "RUSTDOC", "/toolchain/bin/rustdoc",
        "--setenv", "CARGO_BUILD_JOBS", "1",
        "--setenv", "CARGO_INCREMENTAL", "0",
        "--setenv", "CARGO_PROFILE_DEV_DEBUG", "0",
        "--setenv", "CARGO_PROFILE_TEST_DEBUG", "0",
        "--setenv", "CARGO_TERM_COLOR", "never",
        "--setenv", "GIT_TERMINAL_PROMPT", "0",
        "--setenv", "SSL_CERT_FILE", "/etc/ssl/certs/ca-certificates.crt",
        "--setenv", "TMPDIR", "/work", "--setenv", "LANG", "C",
    ]
    if linker is not None:
        args += ["--setenv", "CC", linker,
                 "--setenv", "RUSTFLAGS", "-C linker=" + linker]
    if archiver is not None:
        args += ["--setenv", "AR", archiver]
    if vendor is not None:
        args += ["--ro-bind", str(vendor), "/vendor.tar"]
    args += ["--remount-ro", "/", "--chdir", "/work", "--",
             "/usr/bin/python3", "-I", "-c", INNER, op]
    return args


def event(message):
    print("MATTER_EXEC_EVENT=" + message, flush=True)


# Fixed categories only; raw compiler output stays in the private log.
def cargo_diagnostic(line):
    if re.search(r"linker .+ not found", line):
        return 76, "Error: enlazador C no encontrado"
    if re.search(r"linking with .+ failed|cannot find -l|undefined reference|collect2: error|cannot find crt", line):
        return 77, "Error: fallo del enlazador o biblioteca de sistema"
    if "No space left on device" in line:
        return 78, "Error: espacio de trabajo aislado agotado"
    if re.match(r"error\[E[0-9]{4}\]:", line):
        return 79, "Error Rust " + line[6:11]
    if re.match(r"test result: FAILED\.|error: test failed", line):
        return 80, "Error: pruebas fallidas"
    if re.search(r"failed to (download|get|load source for)|no matching package named|failed to verify the checksum|checksum.*(failed|changed)", line):
        return 81, "Error: dependencia no disponible o integridad fallida"
    if re.match(r"error: could not compile ", line):
        return 69, "Error: compilacion Cargo fallida"
    if re.match(r"error:", line):
        return 69, "Error: Cargo; detalle en registro privado"
    return None


# Recognize Cargo/libtest metadata, not arbitrary diagnostics or host paths.
TEST_RESULT = re.compile(
    r"test result: (ok|FAILED)\. ([0-9]{1,7}) passed; ([0-9]{1,7}) failed; "
    r"([0-9]{1,7}) ignored;(?: ([0-9]{1,7}) measured;)?"
    r"(?: ([0-9]{1,7}) filtered out;)?"
)
RELATIVE_TEST_FILE = r"(?:src|tests|examples|benches)/(?:[A-Za-z0-9_-]+/)*[A-Za-z0-9_.-]+\.rs"
TEST_NAME = r"[A-Za-z0-9_]+(?:::[A-Za-z0-9_]+)*"
TEST_CASE = re.compile(
    r"test (" + TEST_NAME + r"|" + RELATIVE_TEST_FILE + r" - "
    + TEST_NAME + r" \(line [0-9]{1,7}\)) \.\.\. (ok|FAILED|ignored)"
    r"(?:, [^\r\n]*)?"
)


def public_test_name(name):
    return name if len(name) <= 132 else name[:129] + "..."


def progress_line(raw):
    # Never forward raw diagnostics, paths, arbitrary test stdout or environment.
    line = raw.decode("utf-8", "replace").strip()
    match = re.fullmatch(r"(Compiling|Checking|Downloading|Downloaded) ([a-zA-Z0-9_-]{1,60}) v([0-9][a-zA-Z0-9.+-]{0,30})", line)
    if match:
        return " ".join(match.groups())
    match = re.fullmatch(r"Running (?:unittests )?(" + RELATIVE_TEST_FILE + r") \([^()\r\n]+\)", line)
    if match:
        return "Suite: " + public_test_name(match.group(1))
    match = re.fullmatch(r"Doc-tests ([A-Za-z0-9_-]{1,100})", line)
    if match:
        return "Suite doc-tests: " + match.group(1)
    match = re.fullmatch(r"running ([0-9]{1,7}) tests?", line)
    if match:
        return "Pruebas iniciadas: " + match.group(1)
    match = TEST_CASE.fullmatch(line)
    if match:
        return "Prueba: " + public_test_name(match.group(1)) + " ... " + match.group(2)
    match = TEST_RESULT.match(line)
    if match:
        passed, failed, ignored, measured, filtered = [int(n or 0) for n in match.groups()[1:]]
        return (f"Suite: {passed} aprobadas; {failed} fallidas; {ignored} ignoradas; "
                f"{measured} medidas; {filtered} filtradas")
    diagnostic = cargo_diagnostic(line)
    if diagnostic:
        return diagnostic[1]
    if re.match(r"^warning(?:\[[A-Z0-9]+\])?:", line):
        return "Diagnostico Cargo: warning"
    if re.match(r"^Finished [a-z]+ profile", line):
        return "Compilacion terminada"
    return None


def execute(args, log, output=None, test_report=False):
    # Drain all output but retain at most one MiB. Emit only typed public events.
    with subprocess.Popen(args, env={"PATH": "/usr/bin:/bin"},
                          stdin=subprocess.DEVNULL,
                          stdout=output if output is not None else subprocess.PIPE,
                          stderr=subprocess.PIPE if output is not None else subprocess.STDOUT) as proc:
        stream = proc.stderr if output is not None else proc.stdout
        remaining = MIB
        totals = [0] * 6  # completed suites, passed, failed, ignored, measured, filtered
        failure = 69
        for chunk in iter(lambda: stream.readline(4096), b""):
            if remaining:
                size = min(remaining, len(chunk))
                log.write(chunk[:size])
                remaining -= size
            if chunk.endswith(b"\n"):
                line = chunk.decode("utf-8", "replace").strip()
                diagnostic = cargo_diagnostic(line)
                if diagnostic and failure == 69:
                    failure = diagnostic[0]
                if test_report:
                    result = TEST_RESULT.match(line)
                    if result:
                        totals[0] += 1
                        for index, value in enumerate(result.groups()[1:], 1):
                            totals[index] += int(value or 0)
                status = progress_line(chunk)
                if status:
                    event(status)
        code = proc.wait()
        if test_report:
            print("MATTER_EXEC_TEST_TOTALS=" + ",".join(map(str, totals)), flush=True)
        return code, failure


def main(root, revision, snapshot, op):
    os.umask(0o077)
    if op not in OPS or not isolation_ready():
        return 65
    event("Limites y privilegios verificados")
    stage = 70
    try:
        if not re.fullmatch(r"[0-9a-f]{40}", revision):
            return stage
        root = Path(root)
        snapshot = Path(snapshot)
        if not root.is_absolute() or root.resolve(strict=True) != root:
            return stage
        if snapshot.resolve(strict=True) != snapshot or snapshot.name != revision:
            return stage
        if (snapshot / "revision").read_text().strip() != revision:
            return stage
        bundle = snapshot / "eval"
        if (bundle / "BASE_SHA").read_text().strip() != revision:
            return stage
        event("Snapshot y revision verificados")
        stage = 71
        toolchain = Path(json.loads((bundle / "EVAL_CORE.json").read_text())["sysroot"])
        if (not toolchain.is_absolute() or toolchain.resolve(strict=True) != toolchain
                or toolchain.parent.name != "toolchains"
                or not (toolchain / "bin/cargo").is_file()
                or not (toolchain / "bin/rustc").is_file()):
            return stage
        event("Toolchain Rust verificado")
        stage = 72
        target = root / "target"
        info = target.lstat()
        if not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o022:
            return stage
        private = private_dir(target / "matter-exec-private", create=True)
        fd = os.open(private / "lock", os.O_CREAT | os.O_RDWR | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
        with os.fdopen(fd, "r+b") as lock:
            private_file(private / "lock")
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                return 68
            stage = 73
            data = git(root, ["show", revision + ":Cargo.lock"], stdout=subprocess.PIPE).stdout
            if len(data) > MIB:
                return stage
            key = locked_registry(data)
            stage = 72
            vendor = private / ("vendor-" + key + ".tar")
            cached = vendor.exists() or vendor.is_symlink()
            if cached:
                if private_file(vendor).st_size == 0:
                    return stage
            if op == "fetch" and cached:
                event("Dependencias fijadas ya disponibles")
                return 0
            if op not in {"fetch", "fmt"} and not cached:
                return 67
            # Never delete existing dependency archives; bound total cache size.
            if op == "fetch":
                existing = sum(private_file(item).st_size for item in private.glob("vendor-*.tar"))
                if existing + LIMIT > 1024 * MIB:
                    return stage
            event("Cache y Cargo.lock verificados")
            linker = archiver = None
            if op in COMPILE_OPS:
                stage = 75
                linker = select_linker()
                archiver = system_binary("ar")
            stage = 74
            with tempfile.TemporaryDirectory(prefix="job-", dir=private) as tmp:
                temporary = Path(tmp)
                archive = temporary / "source.tar"
                with archive.open("xb") as output:
                    git(root, ["archive", "--format=tar", revision], stdout=output)
                if archive.stat().st_size > 64 * MIB:
                    return stage
                command = sandbox(op, archive, toolchain,
                                  vendor if cached and op != "fmt" else None,
                                  linker, archiver)
                # Test namespace creation before Cargo; never fallback.
                probe = command[:-5] + ["/usr/bin/true"]
                if subprocess.run(probe, env={"PATH": "/usr/bin:/bin"},
                                  stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                                  stderr=subprocess.DEVNULL).returncode != 0:
                    return 65
                event("Sandbox verificado")
                log_path = temporary / "log"
                if linker is not None:
                    # Compile and link a fixed C program inside the same policy.
                    stage = 75
                    probe = command[:-5] + [
                        "/usr/bin/python3", "-I", "-c",
                        "import os, pathlib, subprocess; "
                        "p=pathlib.Path('/work/linker-probe.c'); "
                        "p.write_text('int main(void) { return 0; }'); "
                        "subprocess.run([os.environ['CC'], str(p), '-o', '/work/linker-probe'], check=True)",
                    ]
                    with log_path.open("xb") as log:
                        checked, _ = execute(probe, log)
                    if checked != 0:
                        os.replace(log_path, private / "last.log")
                        return stage
                    event("Enlazador C verificado dentro del sandbox")
                event("Iniciando Cargo")
                stage = 69
                with log_path.open("ab" if linker is not None else "xb") as log:
                    if op == "fetch":
                        pending = temporary / "vendor.tar"
                        with pending.open("xb") as output:
                            code, failure = execute(command, log, output)
                        if code == 0 and 0 < pending.stat().st_size <= LIMIT:
                            os.link(pending, vendor)
                            pending.unlink()
                        elif code == 0:
                            code = 1
                    else:
                        code, failure = execute(command, log, test_report=(op == "test"))
                os.replace(log_path, private / "last.log")
                if code:
                    print("MATTER_EXEC_CARGO_EXIT=" + str(code), flush=True)
                return 0 if code == 0 else failure
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError):
        return stage


def self_test():
    import unittest

    class SecurityTests(unittest.TestCase):
        def test_limits_fail_closed(self):
            with tempfile.TemporaryDirectory() as path:
                cgroup = Path(path)
                for name, value in {
                    "cpu.max": "75000 100000", "memory.max": str(1536 * MIB),
                    "memory.swap.max": "0", "pids.max": "64",
                }.items():
                    (cgroup / name).write_text(value)
                self.assertTrue(resource_limits_ok(cgroup, "NoNewPrivs:\t1\n", 1000))
                self.assertFalse(resource_limits_ok(cgroup, "NoNewPrivs:\t0\n", 1000))
                self.assertFalse(resource_limits_ok(cgroup, "NoNewPrivs:\t1\n", 0))
                (cgroup / "pids.max").write_text("max")
                self.assertFalse(resource_limits_ok(cgroup, "NoNewPrivs:\t1\n", 1000))

        def test_lock_and_sandbox(self):
            data = b'[[package]]\nname = "matter-base"\nversion = "1"\n'
            self.assertEqual(locked_registry(data), hashlib.sha256(data).hexdigest())
            with self.assertRaises(ValueError):
                locked_registry(data + b'[[package]]\nname = "x"\nsource = "git+x"\n')
            offline = sandbox("test", "/fixture/source", "/fixture/toolchain", "/fixture/vendor")
            fetch = sandbox("fetch", "/fixture/source", "/fixture/toolchain")
            self.assertIn("--unshare-all", offline)
            self.assertIn("--unshare-user", offline)
            self.assertIn("--disable-userns", offline)
            self.assertIn("--remount-ro", offline)
            self.assertNotIn("--share-net", offline)
            self.assertIn("--share-net", fetch)
            self.assertNotIn("--bind", offline)
            self.assertNotIn("--bind", fetch)
            self.assertNotIn("/home", offline)
            self.assertNotIn("/run", offline)
            self.assertEqual(offline[:-5][-1], "--")
            compile(INNER, "<sandbox>", "exec")
            self.assertEqual(progress_line(b"running 42 tests\n"), "Pruebas iniciadas: 42")
            self.assertEqual(progress_line(b"test a::b ... ok\n"), "Prueba: a::b ... ok")
            self.assertEqual(progress_line(b"test a::b ... ignored, private reason\n"), "Prueba: a::b ... ignored")
            self.assertEqual(progress_line(b"test a::c ... FAILED\n"), "Prueba: a::c ... FAILED")
            self.assertEqual(progress_line(b"Running tests/control_ipc.rs (/work/target/debug/deps/control_ipc-123)\n"), "Suite: tests/control_ipc.rs")
            self.assertEqual(progress_line(b"Doc-tests matter_base\n"), "Suite doc-tests: matter_base")
            self.assertEqual(progress_line(b"test src/lib.rs - api::example (line 10) ... ok\n"), "Prueba: src/lib.rs - api::example (line 10) ... ok")
            self.assertEqual(progress_line(b"test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 3 filtered out;\n"), "Suite: 2 aprobadas; 0 fallidas; 1 ignoradas; 0 medidas; 3 filtradas")
            self.assertIsNone(progress_line(b"Running /home/secret.rs (anything)\n"))
            self.assertIsNone(progress_line(b"test /home/secret ... ok\n"))
            self.assertIsNone(progress_line(b"secret=/home/other/token\n"))
            self.assertEqual(progress_line(b"error: /private/path\n"), "Error: Cargo; detalle en registro privado")
            self.assertEqual(cargo_diagnostic("error: linker cc not found")[0], 76)
            self.assertEqual(cargo_diagnostic("error: linking with cc failed: exit status: 1")[0], 77)
            self.assertEqual(cargo_diagnostic("error[E0308]: private value"), (79, "Error Rust E0308"))
            self.assertEqual(cargo_diagnostic("error: No space left on device")[0], 78)
            self.assertEqual(cargo_diagnostic("test result: FAILED. 1 passed; 1 failed; 0 ignored;")[0], 80)
            self.assertNotIn("/private/path", progress_line(b"error: /private/path\n"))
            linked = sandbox("test", "/fixture/source", "/fixture/toolchain", "/fixture/vendor",
                             "/usr/bin/x86_64-linux-gnu-gcc", "/usr/bin/x86_64-linux-gnu-ar")
            self.assertIn("-C linker=/usr/bin/x86_64-linux-gnu-gcc", linked)
            self.assertIn("CC", linked)
            self.assertIn("AR", linked)
            self.assertIn("/usr/libexec", linked)
            self.assertNotIn("/etc/alternatives", linked)
            self.assertTrue(allowed_system_binary("gcc", Path("/usr/bin/x86_64-linux-gnu-gcc-14")))
            self.assertTrue(allowed_system_binary("clang", Path("/usr/lib/llvm-19/bin/clang")))
            self.assertTrue(allowed_system_binary("ar", Path("/usr/bin/x86_64-linux-gnu-ar")))
            for invalid in ("/usr/bin/claude", "/usr/bin/cc", "/home/user/.local/bin/gcc"):
                self.assertFalse(allowed_system_binary("gcc", Path(invalid)))
            self.assertFalse(allowed_system_binary("clang", Path("/usr/bin/claude")))
            from unittest.mock import patch
            with patch(__name__ + ".system_binary", side_effect=[FileNotFoundError(), "/usr/lib/llvm-19/bin/clang"]) as resolve:
                self.assertEqual(select_linker(), "/usr/lib/llvm-19/bin/clang")
                self.assertEqual([call.args[0] for call in resolve.call_args_list], ["gcc", "clang"])
            self.assertNotIn("--share-net", linked)
            self.assertNotIn("--bind", linked)

    suite = unittest.defaultTestLoader.loadTestsFromTestCase(SecurityTests)
    return 0 if unittest.TextTestRunner().run(suite).wasSuccessful() else 1


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    if len(sys.argv) != 5:
        sys.exit(65)
    sys.exit(main(*sys.argv[1:]))
