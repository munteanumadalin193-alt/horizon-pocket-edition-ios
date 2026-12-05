# Entity Culling for Horizon PE

In GitHub Actions, run **ios** from **entity-culling-mod** with **Make and keep the unsigned .ipa** enabled. Leave both mod input fields empty to stage the branch's built-in Entity Culling package.

In a world, open **Options → Mods → Entity Culling → Config**. The two switches control the entire mod and its block-entity pass. The two sliders control the trace distance and how far the sampled bounds extend past the model. The counters show the latest world frame's culled and retained render candidates.

The mod uses the current camera and verified opaque terrain from the render world. It leaves ticking and sound alone. Its block-entity pass covers the separately submitted chest, banner, skull and sign geometry. Beds and sign boards are part of Horizon's terrain meshes and follow terrain visibility. Item frames are ordinary entities in Horizon and use the entity pass.

The original [Entity Culling](https://modrinth.com/mod/entityculling) project by tr7zw inspired this Horizon PE implementation.
