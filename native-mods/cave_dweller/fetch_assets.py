#!/usr/bin/env python3
"""Fetch the original MIT-licensed media from a pinned source revision."""
import hashlib
import json
from pathlib import Path
from urllib.request import urlopen

REV = "d3c6bc8ab20321acfc282b6dcb04665e55fdda87"
BASE = f"https://raw.githubusercontent.com/SiverDX/cave_dweller/{REV}/src/main/resources/assets/cave_dweller/"
ROOT = Path(__file__).resolve().parent / "assets" / "cave_dweller"
SOUNDS = (
    "cavenoise_1", "cavenoise_2", "cavenoise_3", "cavenoise_4",
    "chase_1", "chase_2", "chase_3", "chase_4",
    "chase_step_1", "chase_step_2", "chase_step_3", "chase_step_4",
    "disappear", "dweller_death", "dweller_hurt_1", "dweller_hurt_2",
    "dweller_hurt_3", "dweller_hurt_4", "flee_1", "flee_2", "spotted",
)
FILES = [f"sounds/{name}.ogg" for name in SOUNDS] + [
    "textures/entity/cave_dweller_texture.png",
    "textures/entity/cave_dweller_eyes_texture.png",
    "textures/entity/cave_dweller.png.mcmeta",
    "geo/cave_dweller.geo.json",
    "animations/cave_dweller.animation.json",
]

def main():
    hashes = {}
    for name in FILES:
        with urlopen(BASE + name, timeout=60) as response:
            data = response.read(32 * 1024 * 1024 + 1)
        if len(data) > 32 * 1024 * 1024:
            raise ValueError(f"oversized asset: {name}")
        if name.endswith(".ogg") and not data.startswith(b"OggS"):
            raise ValueError(f"invalid OGG: {name}")
        if name.endswith(".png") and not data.startswith(bytes.fromhex("89504e470d0a1a0a")):
            raise ValueError(f"invalid PNG: {name}")
        if name.endswith((".json", ".mcmeta")):
            json.loads(data)
        target = ROOT / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        if name == "textures/entity/cave_dweller_texture.png":
            (target.parent / "cave_dweller.png").write_bytes(data)
        hashes[name] = hashlib.sha256(data).hexdigest()
    print(json.dumps(hashes, indent=2, sort_keys=True))

if __name__ == "__main__":
    main()
