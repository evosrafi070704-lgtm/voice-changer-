# Stage 1 — Project structure

Package: `com.rafidev.voicechanger`  
Application: RAFI DEV Voice Changer  
Developer: Rafi Dev  
Minimum API: 28 (Android 9)

## Source layout

```
android/                 Android platform host
  app/                   Gradle application module
app/                     App-level orchestration contracts
audio/                   Audio I/O and stream contracts
compatibility/            Capability detection and honest support matrix
permissions/              Runtime permission policy
presets/                  Preset catalog and persistence contracts
services/                 Foreground audio service and overlay service
tests/                    Cross-module test plan and fixtures
ui/                       Compose screens and design system
rust/voice_engine/        Platform-independent DSP library
```

The existing Gradle module remains at `android/app`. The top-level directories outside `android/` hold platform-independent Kotlin source contracts and documentation; they are not separate Gradle modules yet. This avoids duplicate source sets while the implementation is being migrated.

## Runtime boundaries

- UI never owns the audio callback.
- Kotlin owns Android permissions, AudioRecord/AudioTrack, lifecycle and service APIs.
- Rust owns sample processing and must not call Android APIs.
- JNI exposes bounded, allocation-free processing calls.
- Preset changes are passed as parameter snapshots at audio-block boundaries.
- Microphone samples remain on-device. No recording upload or network audio path exists.

## Android compatibility truth

Internal monitoring/processing is the first supported mode. Android public APIs do not let an ordinary app replace another app's microphone stream globally. Shizuku is not a universal microphone-injection API. External routing is a separate optional adapter and must report unsupported when no device-specific privileged implementation exists.

## Implementation sequence

1. Architecture and module boundaries (this stage).
2. Rust DSP primitives and deterministic tests.
3. JNI bridge and native library build.
4. Kotlin microphone capture + processed playback.
5. Preset profiles and runtime switching.
6. Mixer/custom profile persistence.
7. Overlay bubble service.
8. Compatibility and optional Shizuku detection.
9. Liquid Glass UI polish and localization.
10. Device/build verification and release packaging.

A stage is complete only when source exists and its tests/build checks pass. UI controls must not be marked functional until connected to the underlying engine.
