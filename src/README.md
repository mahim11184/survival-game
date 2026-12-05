# Source layout

- `main.rs` starts the Bevy application and registers plugins.
- `player/` contains the third-person player and camera prototype.
- `world/` creates the initial deterministic forest scene.
- `survival/` contains the starter health, hunger, and thirst HUD.

The forest is spawned once during startup; it is not regenerated while the player moves.