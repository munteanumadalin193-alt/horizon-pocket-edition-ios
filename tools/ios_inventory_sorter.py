#!/usr/bin/env python3
"""Stage the branch-local Inventory Sorter package for the iOS executable."""

import argparse
import json
from pathlib import Path

import ios_native_sdk as sdk


def stage(out: Path) -> None:
    mod_id = "inventory_sorter"
    source = sdk.ROOT / "native-mods" / mod_id
    paths = [source / name for name in ("Cargo.toml", "horizon-mod.toml", "README.md")]
    for directory in ("src", "assets"):
        paths.extend(path for path in sorted((source / directory).rglob("*")) if path.is_file())
    files = {path.relative_to(source): path.read_bytes() for path in paths}
    plan = sdk.plan({name.as_posix(): data for name, data in files.items()})
    if plan["id"] != mod_id or plan["side"] != "Client":
        raise RuntimeError("unexpected Inventory Sorter package identity")

    manifest = sdk.GAME / "Cargo.toml"
    text = manifest.read_text(encoding="utf-8")
    head = "[target.'cfg(target_os = \"ios\")'.dependencies]\n"
    if text.count(head) != 1 or sdk.MARK in text:
        raise RuntimeError("unexpected iOS manifest; stage only once")

    for name, data in files.items():
        target = out / "horizon-native-mods" / mod_id / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)

    # The client already links this workspace crate for its click planner.
    # Give the SDK-generated built-in table an alias to the same crate.
    dependency = (
        'hmod-inventory_sorter = { package = "inventory_sorter", '
        'path = "../../native-mods/inventory_sorter" }\n'
    )
    manifest.write_text(text.replace(head, head + sdk.MARK + "\n" + dependency), encoding="utf-8")
    sdk.BUILT.write_text(sdk.built_mods([plan]), encoding="utf-8")
    print(json.dumps({"mods": [{"id": mod_id, "version": plan["version"]}]}))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out", type=Path)
    stage(parser.parse_args().out.resolve())


if __name__ == "__main__":
    main()
