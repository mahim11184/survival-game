# Android build notes

Android builds require Android SDK command-line tools, Android NDK, and the Rust target `aarch64-linux-android`.

The GitHub Actions workflow installs the Android toolchain and attempts an arm64 APK build. Treat the first workflow run as a toolchain compatibility check; inspect its logs before considering the APK install-ready.
