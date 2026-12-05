#!/usr/bin/env python3
"""Verify and extract the exact Voice Chat 1.0.3 release; never modify the archive."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import stat
import sys
import re
import shutil
import tomllib
import zipfile

import ios_native_sdk as sdk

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
    print(f"Verified and extracted Voice Chat to {out}", file=sys.stderr)

def inline_opus(out):
    """Flatten the vendored crate into the native build copy, retaining its defaults."""
    src = out / "src"
    vendored = src / "opus-rs"
    codec = src / "opus_rs"
    original = tomllib.loads((vendored / "Cargo.toml").read_text())
    if original["package"]["name"] != "opus-rs":
        raise SystemExit("Unexpected vendored codec identity")
    if original.get("dependencies") or original.get("target"):
        raise SystemExit("Unexpected vendored codec dependencies")
    shutil.copytree(vendored / "src", codec)
    (codec / "lib.rs").rename(codec / "mod.rs")

    # The old crate root is now crate::opus_rs. The macro is still exported
    # at the actual crate root by #[macro_export], so leave its path alone.
    for path in sorted(codec.rglob("*.rs")):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"\bcrate::(?!tell_frac_inline\b)", "crate::opus_rs::", text)
        path.write_text(text, encoding="utf-8")

    for relative, old, new in [
        ("lib.rs", "pub mod engine;", "pub mod engine;\npub mod opus_rs;"),
        ("engine/mod.rs", "pub use opus_rs;", "pub use crate::opus_rs;"),
        ("engine/opus.rs", "use opus_rs::{", "use crate::opus_rs::{"),
    ]:
        path = src / relative
        text = path.read_text(encoding="utf-8")
        if text.count(old) != 1:
            raise SystemExit(f"Unexpected Opus import anchor in {relative}")
        path.write_text(text.replace(old, new), encoding="utf-8")

    manifest = out / "Cargo.toml"
    text = manifest.read_text(encoding="utf-8")
    cargo = tomllib.loads(text)
    if cargo["dependencies"]["opus-rs"] != {"path": "src/opus-rs"}:
        raise SystemExit("Unexpected Opus path dependency")
    text, count = re.subn(r'(?m)^opus-rs = \{ path = "src/opus-rs" \}\n', "", text)
    if count != 1 or cargo.get("features"):
        raise SystemExit("Unexpected Voice Chat Cargo layout")

    # The SDK's native-only generator rejects target dependency tables. The
    # archive's sole target table is WASM-only randomness, irrelevant to iOS.
    wasm = '[target.\'cfg(target_arch = "wasm32")\'.dependencies]\ngetrandom = { version = "0.2", features = ["js"] }\n'
    if text.count(wasm) != 1:
        raise SystemExit("Unexpected WASM dependency table")
    text = text.replace(wasm, "")
    features = dict(original["features"])
    # Upstream has an avx2 cfg but no manifest feature; declare it off by default.
    features.setdefault("avx2", [])
    text += "\n[features]\n" + "".join(
        f"{name} = {json.dumps(values)}\n" for name, values in features.items()
    )
    tomllib.loads(text)
    manifest.write_text(text, encoding="utf-8")
    # The original archive and its COPYING.OPUS remain intact. Only the
    # extracted build copy loses the obsolete nested Cargo package.
    shutil.rmtree(vendored)
    print("Inlined Opus codec with original std/heap defaults", file=sys.stderr)


def replace_once(path, old, new):
    text = path.read_text(encoding="utf-8")
    if text.count(old) != 1:
        raise SystemExit(f"Voice Chat: expected exactly one anchor in {path}: {old!r}")
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


def register(out, catalog):
    """Register the modern hook crate and supply the direct engine helpers."""
    files = {
        path.relative_to(out).as_posix(): path.read_bytes()
        for path in out.rglob("*") if path.is_file()
    }
    # Only the planner gets a scalar native table: the direct engine hooks already
    # replace the source injections. Keep the original runtime manifest.
    manifest = tomllib.loads(files["horizon-mod.toml"].decode("utf-8"))
    planning_files = dict(files)
    header = files["horizon-mod.toml"].decode("utf-8").split("[[native.module]]", 1)[0]
    planning_files["horizon-mod.toml"] = header.encode("utf-8")
    plan = sdk.plan(planning_files)
    if plan["id"] != "voice_chat" or plan["version"] != "1.0.3":
        raise SystemExit("Unexpected Voice Chat SDK plan")
    # hooks.rs is include!()'d at the crate root, not a Rust submodule.
    plan["hooks"] = "crate::hooks"
    # CARGO_PKG_NAME becomes hmod-voice_chat under the SDK generator.
    # The network, settings and runtime ownership must still use voice_chat.
    engine = files["src/engine/mod.rs"].decode("utf-8")
    old = 'pub const ID: &str = env!("CARGO_PKG_NAME");'
    if engine.count(old) != 1:
        raise SystemExit("Unexpected Voice Chat runtime ID declaration")
    files["src/engine/mod.rs"] = engine.replace(old, 'pub const ID: &str = "voice_chat";').encode("utf-8")
    files["horizon-mod.toml"] = planning_files["horizon-mod.toml"]
    # include! expands inside an existing engine module; inner documentation
    # comments in upstream helper files are not legal at that position.
    for name in sorted(files):
        if name.startswith("src/mixins/") and name.endswith(".rs"):
            helper = files[name].decode("utf-8")
            helper = re.sub(r"(?m)^(\s*)//!", r"\1//", helper)
            files[name] = helper.encode("utf-8")
    sdk.unpack(ROOT / sdk.MODS_DIR, plan["id"], files, plan)
    sdk.workspace_member()
    path = f"../../{sdk.MODS_DIR}/voice_chat"
    # Engine injection helpers import voice_chat; the executable imports the
    # generated hmod_voice_chat library. Both resolve to the same Cargo package.
    target = '[target.\'cfg(target_os = "ios")\'.dependencies]\n'
    replace_once(ROOT / "crates/horizon-client/Cargo.toml", target,
                 target + f'voice_chat = {{ package = "hmod-voice_chat", path = "{path}" }}\n')
    replace_once(sdk.GAME / "Cargo.toml", 'features = ["horizon-extras"]',
                 'features = ["horizon-extras", "voice-chat-engine"]')
    replace_once(sdk.GAME / "Cargo.toml", target,
                 target + sdk.MARK + f'\nhmod-voice_chat = {{ path = "{path}" }}\n')
    sdk.BUILT.write_text(sdk.built_mods([plan]), encoding="utf-8")

    package = catalog / "horizon-native-mods" / plan["id"]
    package.mkdir(parents=True, exist_ok=False)
    # Runtime package uses the original signed-off release content, not
    # generated Cargo metadata or the legacy mixin compiler's helper files.
    for name, data in files.items():
        dest = package / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(data)
    print(json.dumps({"mods": [{"id": plan["id"], "version": plan["version"]}]}))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    parser.add_argument("--catalog", type=Path, required=True)
    args = parser.parse_args()
    out = args.output.resolve()
    extract(out)
    inline_opus(out)
    register(out, args.catalog.resolve())

if __name__ == "__main__":
    main()
