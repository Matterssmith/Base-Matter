#!/usr/bin/env python3
"""Copy only Rust link inputs into a private revision-bound recovery snapshot.
Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
"""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def bundle(source, destination, revision):
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise ValueError("invalid Eval revision")
    source = source.resolve(strict=True)
    if (source / "BASE_SHA").read_text().strip() != revision:
        raise ValueError("Eval revision mismatch")
    destination.mkdir(mode=0o700)
    copied = set()

    def checked(relative):
        path = Path(relative)
        if path.is_absolute() or not path.parts or ".." in path.parts:
            raise ValueError("invalid Eval artifact path")
        actual = source / path
        if actual.resolve(strict=True) != actual:
            raise ValueError("symlink in Eval artifact path")
        return actual

    def copy(relative):
        relative = Path(relative)
        if relative in copied:
            return
        actual = checked(relative)
        if not actual.is_file():
            raise ValueError("Eval artifact is not a file")
        output = destination / relative
        output.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        subprocess.run(["cp", "--reflink=auto", "--", str(actual), str(output)], check=True)
        copied.add(relative)

    for name, required in (
        ("EVAL_CORE.json", {"matter_base"}),
        ("EVAL_SDK.json", {"baileys_rs", "matter_baileys_rust", "prost", "tokio", "serde_json"}),
    ):
        manifest = json.loads(checked(name).read_text())
        if not required.issubset(manifest["externs"]):
            raise ValueError("incomplete Eval manifest")
        for value in manifest["externs"].values():
            path = Path(value)
            if not path.parts or path.parts[0] != "release" or path.suffix != ".rlib":
                raise ValueError("invalid Eval library")
            copy(path)
        for value in manifest["native"]:
            path = Path(value)
            if path.parts[:2] != ("release", "build"):
                raise ValueError("invalid native Eval path")
            directory = checked(path)
            if not directory.is_dir():
                raise ValueError("missing native Eval directory")
            (destination / path).mkdir(mode=0o700, parents=True, exist_ok=True)
            for child in directory.rglob("*"):
                relative = child.relative_to(source)
                checked(relative)
                if child.is_file():
                    copy(relative)
                elif child.is_dir():
                    (destination / relative).mkdir(mode=0o700, parents=True, exist_ok=True)
                else:
                    raise ValueError("unsupported native Eval artifact")
        copy(name)

    deps = checked("release/deps")
    for item in deps.iterdir():
        if item.suffix in {".rlib", ".so", ".rmeta"}:
            copy(item.relative_to(source))
    copy("BASE_SHA")
    with (destination / "SHA256SUMS").open("x") as output:
        for relative in sorted(copied):
            digest = hashlib.sha256()
            with (destination / relative).open("rb") as artifact:
                for chunk in iter(lambda: artifact.read(1024 * 1024), b""):
                    digest.update(chunk)
            if "\n" in str(relative) or "\\" in str(relative):
                raise ValueError("unsupported Eval artifact name")
            output.write(f"{digest.hexdigest()}  {relative}\n")


if __name__ == "__main__":
    os.umask(0o077)
    try:
        bundle(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])
    except (OSError, ValueError, KeyError, TypeError, subprocess.CalledProcessError) as exc:
        print(f"MATTER_EVAL_BUNDLE_FAILED={exc}", file=sys.stderr)
        sys.exit(1)
