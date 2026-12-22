# RAFI DEV Voice Changer — Rust DSP core

Stage 2 adds an allocation-free mono PCM effects engine. It includes a two-grain variable-delay pitch effect, 3-band tone control, broad spectral tilt, noise gate, low-pass filter, echo and a three-line feedback reverb.

## Build and test
```sh
cargo test --workspace
cargo test -p rafi_voice_engine --release
```

## DSP controls
- `pitch_semitones`: -12 to +12 semitones. The current real-time grain shifter is an effect-quality algorithm and may introduce transient/grain artifacts.
- `spectral_tilt_db`: broad tonal tilt only. It is NOT true formant shifting.
- `eq_low_db`, `eq_mid_db`, `eq_high_db`: three-band tone controls.
- `noise_gate_threshold`: smoothed amplitude gate.
- `delay_mix`, `delay_ms`: feedback echo.
- `reverb_mix`: three delay-line room effect.

The audio callback must call `process()` on preallocated PCM blocks. Construct the engine before starting the stream. Update configuration only at a block boundary. Recreate the engine if the sample rate changes.

This stage does not yet capture a microphone, play monitoring audio, provide JNI, or implement vocal-tract formant shifting. Those belong to later stages; no UI should imply they are already available.
