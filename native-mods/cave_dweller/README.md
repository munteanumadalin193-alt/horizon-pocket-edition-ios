# Cave Dweller — initial native port

This is an experimental, unbuilt source package, not an installable iOS release.
Gameplay reference: the supplied Cave Dweller 1.2.1 source archive, commit
d3c6bc8ab20321acfc282b6dcb04665e55fdda87. Original project credited to Gargin
and cadentem; the source archive declares MIT.

The entity definition uses the supported zombie template and overrides the
three attributes from the original configuration that are supported by that
template. The goal is an initial five-second stare phase after acquiring a
target; the template still owns target acquisition, melee and other behavior.
The original spawn timer, dimensions, stalking, flee logic, climbing,
crawling, custom rendering and animation playback are not implemented.
The original sound slots are muted until the correct asset pack is integrated.

This crate has its own workspace, following the native source-package layout.
It has not been added to the iOS executable or public mod catalog. Build and
runtime verification remain required before enabling it in an IPA.
The original Java archive is not committed. Use the 1.2.1 source assets
rather than mixing them with the older 0.1.1 JAR.

Entity ID: `cave_dweller:cave_dweller`.
