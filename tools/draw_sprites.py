#!/usr/bin/env python3
"""Writes assets/sprite_src/<name>.ron, the letter grids the game's sprites are built from.

    python3 tools/draw_sprites.py [name ...]     # no names: every sheet
    cargo run --example make_sprites             # then build the PNGs

This OVERWRITES the sources it writes: after editing a letter grid by hand, leave that
sheet's name out (or stop running this for it). Standard library only.
"""

import importlib
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
OUT = HERE.parent / "assets" / "sprite_src"

# sheet name -> (module, function)
SHEETS = {
    "player": ("sprites.player", "wanderer"),
    "slash": ("sprites.player", "slash"),
    "chase": ("sprites.enemies", "chase"),
    "patrol": ("sprites.enemies", "patrol"),
    "scout": ("sprites.enemies", "scout"),
    "scittish": ("sprites.enemies", "scittish"),
    "swooper": ("sprites.enemies", "swooper"),
    "brute": ("sprites.enemies", "brute"),
    "spitter": ("sprites.enemies", "spitter"),
    "projectile": ("sprites.enemies", "projectile"),
    "ash_warden": ("sprites.bosses", "ash_warden"),
    "cinder_hound": ("sprites.bosses", "cinder_hound"),
    "coin": ("sprites.pickups", "coin"),
    "items": ("sprites.pickups", "items"),
    "charms": ("sprites.pickups", "charms"),
    "glint": ("sprites.pickups", "glint"),
    "burst": ("sprites.pickups", "burst"),
    "shop": ("sprites.props", "shop"),
    "switch": ("sprites.props", "switch"),
    "wall": ("sprites.props", "wall"),
    "crack": ("sprites.props", "crack"),
    "crumble": ("sprites.props", "crumble"),
    "mover": ("sprites.props", "mover"),
    "barrier": ("sprites.props", "barrier"),
    "grate": ("sprites.props", "grate"),
    "spikes": ("sprites.props", "spikes"),
    "thorns": ("sprites.props", "thorns"),
    "lava": ("sprites.props", "lava"),
}


def build(name):
    module, function = SHEETS[name]
    return getattr(importlib.import_module(module), function)()


def main(names):
    OUT.mkdir(parents=True, exist_ok=True)
    for name in names or SHEETS:
        (OUT / f"{name}.ron").write_text(build(name).to_ron(), encoding="utf-8")
        print(f"wrote assets/sprite_src/{name}.ron")


if __name__ == "__main__":
    main(sys.argv[1:])
