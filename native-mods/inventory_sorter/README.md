# Inventory Sorter

Tap the icons alongside the player inventory or a storage menu to sort the main inventory, sort the container, quick-stack matching item types, or refill partial inventory and hotbar stacks. Open **Options → Mods → Inventory Sorter → Config** for the live settings. The sorter uses ordinary pickup clicks and requires an empty cursor. A bundle can move through an empty slot during sorting. In completely full storage its slot stays in place to avoid inserting items into the bundle.

For an unsigned IPA, run the **iOS** workflow on `inventory-sorter-mod` with **Make and keep the unsigned .ipa** selected and the two optional mod lists empty. The workflow registers this branch-local native SDK package and bundles the custom 16×16 icon textures in the app.

The Java Inventory Sorter projects provided behavior references. The Rust planner uses Horizon's own menu and stack rules and the icons are original.
