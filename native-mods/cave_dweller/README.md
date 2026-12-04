# Cave Dweller — native port in development

Source reference: SiverDX/cave_dweller, revision
d3c6bc8ab20321acfc282b6dcb04665e55fdda87 (1.2.1). See LICENSE.

Run `python3 native-mods/cave_dweller/fetch_assets.py` from the repository root
to retrieve the pinned media before staging the package.

The zombie-backed entity has custom health, damage and movement attributes,
a randomized stare/flee/chase encounter, ordinary native sound slots and a
low-weight Overworld spawn modifier with an altitude filter. Chase delegates
to the template's melee goals. Flee uses a retreat destination, not the Java
short-path algorithm. These are approximations, not parity with the original.
The original sight-angle and invisibility detection, disappearance, chase
timeout, calm timer, skylight check, phase-specific sounds, custom dimensions,
crawling and climbing remain unimplemented. The model and animation files
are source assets only; no renderer consumes them yet.

The package has not been compiled or staged into the iOS executable. The
ordinary workflow does not yet build it. Do not distribute it as a finished
port.

Entity ID: `cave_dweller:cave_dweller`.
