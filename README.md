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

Touch controls, gathering, inventory, terrain streaming, save/load, and full Android gameplay systems are planned next. The current scene is a foundation prototype, not yet a complete survival game.

## Build locally

Install a compatible Rust toolchain, then run:

```sh
cargo run
```

## Android APK

The GitHub Actions workflow builds an optimized ARM64 release APK whenever relevant source, asset, or Android build files change. You can also start a build manually from the repository's **Actions** tab.

Download the generated APK from the successful workflow run's **Artifacts** section. Artifacts are temporary and expire after 14 days.

## Asset folders

Put game assets under `assets/models`, `assets/textures`, and `assets/audio`.
