# RAFI DEV Voice Changer

A native Android voice-effects project by **Rafi Dev**. The audio-processing core is written in Rust; Android audio capture, playback, permissions and UI are hosted by Kotlin.

## Project status

This repository contains the initial engineering foundation. The current Rust engine is a real-time mono PCM effects processor, not yet a neural voice-conversion system. The 30 starter presets are effect profiles and should not be described as guaranteed female/male voice conversion.

## Targets

- Android 9 (API 28) and newer.
- Rust DSP core with a C-compatible/JNI integration boundary.
- Kotlin Android host for microphone capture and audio playback.
- Indonesian and English UI.
- Optional Shizuku integration only for capabilities that genuinely require it.
- Optional floating bubble/window tools, subject to Android overlay and device restrictions.
- No advertisements and no paid runtime dependencies.

## Important Android limitation

A normal third-party Android app cannot replace the microphone input of every other app through public Android APIs. Shizuku and Accessibility do not automatically grant system-wide microphone injection. The first supported mode is processing audio inside this app; external-app routing will be documented only for device/OS configurations where it is technically supported.

## Repository layout

- `rust/voice_engine` — real-time DSP library.
- `android/` — Android application host (being added).
- `docs/` — architecture and compatibility notes.

## Build

Rust workspace:
```sh
cargo test --workspace
```

The Android application build instructions will be added with the Gradle project files.

## Links

- WhatsApp Channel: https://whatsapp.com/channel/0029VbEQ4kaFi8xjYX3xbx2V
- YouTube: https://youtube.com/@subscribe_akun_baru?si=4BSQ-aIILQ0I1wUx
- Support: https://sociabuzz.com/rapi_sja/tribe
