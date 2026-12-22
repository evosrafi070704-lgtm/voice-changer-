# Architecture

## Processing path

Microphone -> Android audio host (Kotlin) -> native bridge -> Rust DSP engine -> playback/output.

The audio callback must avoid blocking I/O, network calls, and allocations. Capture and playback buffers should be reused. Audio focus, runtime microphone permission, foreground-service rules and device-specific latency need explicit handling.

## Compatibility boundary

Android's public SDK does not provide a general API for an ordinary app to inject processed microphone audio into every unrelated app. Shizuku is not a universal microphone-routing permission, and Accessibility is not an audio injection API. The initial reliable mode is in-app monitoring/recording. Any external routing mode must be gated by a verified device-specific implementation and clearly labeled.

## DSP roadmap

1. Low-pass filter and delay baseline.
2. Add pitch shifting and formant-aware processing with latency and quality tests.
3. Add noise gate, compressor, limiter and mixer.
4. Measure end-to-end latency on physical devices.
5. Add Android audio host and JNI integration.
