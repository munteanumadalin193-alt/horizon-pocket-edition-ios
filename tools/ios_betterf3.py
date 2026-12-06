#!/usr/bin/env python3
"""Stage the branch-local BetterF3 package using the standard iOS SDK generator."""
import json
import sys
from pathlib import Path

import ios_native_sdk as sdk
import ios_mod_menu as menu

def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: ios_betterf3.py OUT")
    out = Path(sys.argv[1]).resolve()
    source = sdk.ROOT / "native-mods" / "betterf3"
    files = {}
    for name in ("Cargo.toml", "horizon-mod.toml", "README.md"):
        files[name] = (source / name).read_bytes()
    for directory in ("src", "assets", "data"):
        for path in sorted((source / directory).rglob("*")):
            if path.is_file():
                files[path.relative_to(source).as_posix()] = path.read_bytes()
    p = sdk.plan(files)
    mod_id = p["id"]
    if mod_id != "betterf3" or p["side"] != "Client":
        raise RuntimeError("unexpected BetterF3 package identity")
    target = out / "horizon-native-mods" / mod_id
    for name, data in files.items():
        path = target / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    menu_registry = menu.stage(out)
    menu_files = {path.relative_to(out / "horizon-native-mods" / menu.MOD_ID).as_posix(): path.read_bytes()
                  for path in (out / "horizon-native-mods" / menu.MOD_ID).rglob("*") if path.is_file()}
    menu_plan = sdk.plan(menu_files)
    sdk.unpack(sdk.ROOT / sdk.MODS_DIR, mod_id, files, p)
    sdk.workspace_member()
    manifest = sdk.GAME / "Cargo.toml"
    text = manifest.read_text(encoding="utf-8")
    head = "[target.'cfg(target_os = \"ios\")'.dependencies]\n"
    if text.count(head) != 1 or text.count(sdk.MARK) != 1:
        raise RuntimeError("unexpected iOS manifest; stage only once")
    line = f'hmod-{mod_id} = {{ path = "../../{sdk.MODS_DIR}/{mod_id}" }}\n'
    manifest.write_text(text.replace(head, head + line, 1), encoding="utf-8")
    sdk.BUILT.write_text(sdk.built_mods([menu_plan, p]), encoding="utf-8")
    print(json.dumps({"mods": menu_registry["mods"] + [{"id": mod_id, "version": p["version"]}]}))

if __name__ == "__main__":
    main()
