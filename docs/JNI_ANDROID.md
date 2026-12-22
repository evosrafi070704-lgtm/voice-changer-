# Android JNI bridge — Stage 3

The Rust crate exports `librafi_voice_engine.so` and the Kotlin
`NativeVoiceEngine` wrapper loads it with `System.loadLibrary`.

## Build
The Android workflow builds the Rust library for arm64-v8a, armeabi-v7a and
x86_64 using cargo-ndk, then places the shared libraries in the Android
`jniLibs` source set before Gradle assembles the APK.

## Current bridge contract
- Create and destroy a native DSP engine.
- Update pitch, gain, low-pass, gate, EQ, echo, reverb and spectral tilt.
- Process mono FloatArray blocks in place and reset DSP state.
- Kotlin synchronizes native calls; close only after the audio processing loop stops.

The FloatArray bridge copies each block and allocates a temporary Rust vector. It is
an integration milestone, not the final low-latency audio callback path. Stage 4
will add Android microphone capture, monitoring playback, and a direct-buffer
processing path. This bridge does not inject audio into third-party apps.
