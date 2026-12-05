#!/usr/bin/env python3
"""Verify and extract the exact Voice Chat 1.0.3 release; never modify the archive."""
import argparse
import hashlib
from pathlib import Path, PurePosixPath
import stat
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ARCHIVE = ROOT / "native-mods/voice_chat/voice_chat.hmod"
DIGEST = "09bf106420f68795d0932ec6e58a7914097d53fbdb3ee5d564d1fdc2f5b4d301"

def extract(out):
    if not ARCHIVE.is_file():
        raise SystemExit("Voice Chat archive missing; run the branch's import workflow first")
    if hashlib.sha256(ARCHIVE.read_bytes()).hexdigest() != DIGEST:
        raise SystemExit("Voice Chat archive checksum mismatch")
    out = out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    with zipfile.ZipFile(ARCHIVE) as package:
        names = set()
        for entry in package.infolist():
            path = PurePosixPath(entry.filename)
            if (path.is_absolute() or ".." in path.parts or "\\" in entry.filename
                    or stat.S_ISLNK(entry.external_attr >> 16) or entry.filename in names):
                raise SystemExit(f"Unsafe archive member: {entry.filename}")
            names.add(entry.filename)
        required = {"horizon-mod.toml", "Cargo.toml", "Cargo.lock", "LICENSE", "COPYING.OPUS", "src/lib.rs", "src/opus-rs/Cargo.toml"}
        if not required <= names:
            raise SystemExit(f"Missing package members: {required - names}")
        package.extractall(out)
    manifest = tomllib.loads((out / "horizon-mod.toml").read_text())
    if (manifest["id"], manifest["version"], manifest["native"]["game"]) != ("voice_chat", "1.0.3", "26.3"):
        raise SystemExit("Unexpected Voice Chat identity")
    # The old iOS stage expects horizon-mixin.toml, not these native tables.
    # Do not silently strip them: that would omit the actual audio backend.
    print(f"Verified and extracted Voice Chat to {out}")

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    extract(args.output)

if __name__ == "__main__":
    main()
