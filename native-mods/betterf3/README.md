# BetterF3 for Horizon PE

Native client mod for Minecraft 26.3 / Horizon PE 1.1.4. Open the debug overlay with the debug control or F3. Options > Mods > BetterF3 provides module toggles, title colors, column assignment, value color, background color and opacity, text shadow, spacing and slide duration. Reduced-debug mode hides world-sensitive modules.

On the `betterf3-mod` branch, dispatch the `ios` workflow with Deliver enabled and leave both mod input fields empty. The branch-local staging script compiles the mod into the iOS application and copies its package into the unsigned IPA. No dynamic library is required. The engine bridge is specific to this branch.
