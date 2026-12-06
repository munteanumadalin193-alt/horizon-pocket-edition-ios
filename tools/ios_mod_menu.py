#!/usr/bin/env python3
"""Register the branch-local Mod Menu and stage its package beside the iOS executable."""

import argparse
import json
import tomllib
import zipfile
from pathlib import Path

import ios_native_sdk as sdk

MOD_ID = "mod_menu"
PACKAGE_FILES = ("Cargo.toml", "horizon-mod.toml", "LICENSE", "icon.png")


def stage(out: Path) -> dict:
    source = sdk.ROOT / "native-mods" / MOD_ID
    paths = [source / name for name in PACKAGE_FILES]
    for directory in ("src", "assets", "data"):
        paths.extend(path for path in sorted((source / directory).rglob("*")) if path.is_file())
    files = {path.relative_to(source).as_posix(): path.read_bytes() for path in paths}
    plan = sdk.plan(files)
    if plan["id"] != MOD_ID or plan["side"] != "Client":
        raise ValueError("unexpected Mod Menu package identity")

    manifest = sdk.GAME / "Cargo.toml"
    text = manifest.read_text(encoding="utf-8")
    header = "[target.'cfg(target_os = \"ios\")'.dependencies]\n"
    if text.count(header) != 1 or sdk.MARK in text:
        raise ValueError("unexpected iOS manifest; stage only once on a fresh checkout")

    package = out / "horizon-native-mods" / MOD_ID
    for name, data in files.items():
        target = package / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)

    # The client already uses this workspace crate for the screen's shared logic.
    # Register that same crate under the SDK's generated dependency name.
    dependency = 'hmod-mod_menu = { package = "mod_menu", path = "../../native-mods/mod_menu" }\n'
    manifest.write_text(text.replace(header, header + sdk.MARK + "\n" + dependency, 1), encoding="utf-8")
    sdk.BUILT.write_text(sdk.built_mods([plan]), encoding="utf-8")
    return {"mods": [{"id": MOD_ID, "version": plan["version"]}]}


def check_ipa(ipa: Path, package_root: Path) -> None:
    prefix = "Payload/HorizonPE.app"
    package = package_root / "horizon-native-mods" / MOD_ID
    source = sdk.ROOT / "native-mods" / MOD_ID
    with zipfile.ZipFile(ipa) as archive:
        for path in sorted(package.rglob("*")):
            if path.is_file():
                relative = path.relative_to(package)
                name = f"{prefix}/horizon-native-mods/{MOD_ID}/{relative.as_posix()}"
                if archive.read(name) != (source / relative).read_bytes():
                    raise ValueError(f"Mod Menu package entry differs: {name}")
        for name in (*PACKAGE_FILES, "src/lib.rs", "src/runtime.rs", "src/sprites.rs"):
            archive.getinfo(f"{prefix}/horizon-native-mods/{MOD_ID}/{name}")
        registry = json.loads(archive.read(f"{prefix}/catalog-mods.json"))
        version = tomllib.loads((source / "horizon-mod.toml").read_text(encoding="utf-8"))["version"]
        if registry != {"mods": [{"id": MOD_ID, "version": version}]}:
            raise ValueError("Mod Menu is missing from the app's native mod list")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    parser.add_argument("--check-ipa", type=Path)
    args = parser.parse_args()
    if args.check_ipa:
        check_ipa(args.check_ipa, args.out)
    else:
        print(json.dumps(stage(args.out.resolve())))


if __name__ == "__main__":
    main()
