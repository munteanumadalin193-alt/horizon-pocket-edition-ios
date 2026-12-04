#!/usr/bin/env python3
"""Stage the branch-local Cave Dweller package using the standard iOS SDK generator."""
import json
import subprocess
import sys
from pathlib import Path

import ios_native_sdk as sdk

def main():
    out = Path(sys.argv[1]).resolve()
    source = sdk.ROOT / "native-mods" / "cave_dweller"
    subprocess.run([sys.executable, str(source / "fetch_assets.py")], check=True, stdout=sys.stderr)
    files = {}
    for name in ("Cargo.toml", "horizon-mod.toml", "LICENSE"):
        files[name] = (source / name).read_bytes()
    for directory in ("src", "assets", "data"):
        for path in sorted((source / directory).rglob("*")):
            if path.is_file():
                files[path.relative_to(source).as_posix()] = path.read_bytes()
    p = sdk.plan(files)
    mod_id = p["id"]
    target = out / "horizon-native-mods" / mod_id
    for name, data in files.items():
        path = target / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    sdk.unpack(sdk.ROOT / sdk.MODS_DIR, mod_id, files, p)
    sdk.workspace_member()
    manifest = sdk.GAME / "Cargo.toml"
    text = manifest.read_text(encoding="utf-8")
    head = "[target.'cfg(target_os = \"ios\")'.dependencies]\n"
    if text.count(head) != 1 or sdk.MARK in text:
        raise RuntimeError("unexpected iOS manifest; stage only once")
    line = f'hmod-{mod_id} = {{ path = "../../{sdk.MODS_DIR}/{mod_id}" }}\n'
    manifest.write_text(text.replace(head, head + sdk.MARK + "\n" + line, 1), encoding="utf-8")
    sdk.BUILT.write_text(sdk.built_mods([p]), encoding="utf-8")
    print(json.dumps({"mods": [{"id": mod_id, "version": p["version"]}]}))

if __name__ == "__main__":
    main()
