#!/usr/bin/env python3
"""Copy only Rust link inputs into a private revision-bound recovery snapshot.
Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
"""
import filecmp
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
    dependencies = set()
    manifest_modes = set()

    def checked(relative):
        path = Path(relative)
        if path.is_absolute() or not path.parts or ".." in path.parts:
            raise ValueError("invalid Eval artifact path")
        actual = source / path
        if actual.resolve(strict=True) != actual:
            raise ValueError("symlink in Eval artifact path")
        return actual

    def copy(relative, alias=None):
        relative = Path(relative)
        output_relative = Path(alias) if alias is not None else relative
        actual = checked(relative)
        if not actual.is_file():
            raise ValueError("Eval artifact is not a file")
        output = destination / output_relative
        if output_relative in copied:
            if not filecmp.cmp(actual, output, shallow=False):
                raise ValueError("conflicting Eval dependency filename: " + output.name)
            return
        output.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        subprocess.run(["cp", "--reflink=auto", "--", str(actual), str(output)], check=True)
        copied.add(output_relative)

    for name, required in (
        ("EVAL_CORE.json", {"matter_base"}),
        ("EVAL_SDK.json", {"baileys_rs", "matter_baileys_rust", "prost", "tokio", "serde_json"}),
    ):
        manifest = json.loads(checked(name).read_text())
        if not required.issubset(manifest["externs"]):
            raise ValueError("incomplete Eval manifest")
        manifest_modes.add("dependencies" in manifest)
        if "dependencies" in manifest:
            values = manifest["dependencies"]
            if not isinstance(values, list) or not values:
                raise ValueError("missing Eval dependencies")
            for value in values:
                path = Path(value)
                if not path.parts or path.parts[0] != "release" or path.suffix not in {".rlib", ".rmeta", ".so"}:
                    raise ValueError("invalid Eval dependency")
                dependencies.add(path)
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

    if len(manifest_modes) != 1:
        raise ValueError("mixed Eval manifest formats")
    if manifest_modes == {False}:
        # Compatibility with old builds; never invent a missing dependency set.
        deps = checked("release/deps")
        dependencies.update(item.relative_to(source) for item in deps.iterdir()
                            if item.suffix in {".rlib", ".so", ".rmeta"})
    if not dependencies:
        raise ValueError("empty Eval dependency set")
    # Eval always sees a private, normalized dependency directory. Keep original
    # explicit extern paths and native link inputs as well.
    for path in sorted(dependencies):
        copy(path, Path("release/deps") / path.name)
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
