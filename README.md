# Survival Game

A third-person 3D open-world survival game for Android, built with Rust and Bevy.

**Repository:** [mahim11184/survival-game](https://github.com/mahim11184/survival-game)

## Current prototype

- 3D forest clearing with fixed, deterministic tree and rock placement
- Third-person follow camera
- Keyboard movement for desktop development/testing
- Health, hunger, and thirst prototype HUD
- Placeholder meshes generated in code; external models, textures, and sounds can be added later

## Controls (current prototype)

- **WASD / Arrow keys:** Move
- **Q / E:** Orbit the camera

Touch controls, gathering, inventory, terrain streaming, save/load, and full Android packaging are planned next. The current scene is a foundation prototype, not yet a complete survival game.

## Build locally

Install a compatible Rust toolchain, then run:

```sh
cargo run
```

## Android

The Android workflow is being prepared. Android builds require the Android NDK, SDK, and a supported Rust Android target. Check the Actions tab for build results.

## Asset folders

Put your own assets under `assets/models`, `assets/textures`, and `assets/audio`.
