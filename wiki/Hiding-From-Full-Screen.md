---
summary: How Hide Me plays the den trick, keeps the animal and yard hidden, and brings them back
tags: app, wayland, x11, windows, macos
related: Finding-The-Pointer.md
updated: 2026-12-29
---

# Hide Me

The animal hides only when Hide Me! is chosen in the tray or on the settings page, or when `pitterpat pause` or `pitterpat hide` writes `paused = true`. It plays its den trick once, then stays gone with the bed, bowls, name tag, charms, emotes and cursor toy until Hide Me! is chosen again. A restart while hidden stays hidden and does not play the trick again.

The program reads monitor positions and sizes from `crates/app/src/desk.rs` so the animal can sit on the right screen. It does not inspect other windows or ask whether a screen is full.
