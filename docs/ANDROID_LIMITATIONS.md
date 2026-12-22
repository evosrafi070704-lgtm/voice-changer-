# Android audio compatibility

An ordinary Android app can capture microphone audio only after runtime permission and can play processed monitoring audio through its own output stream. It cannot universally replace the microphone source consumed by WhatsApp, Telegram, Discord or other unrelated apps using public Android APIs.

Shizuku provides access to selected privileged shell/system operations where authorized; it is not a generic audio HAL hook and does not by itself inject processed PCM into another app's recording session. Accessibility is for UI interaction and is not an audio-routing permission.

The application therefore separates:
- **Internal processing:** capture -> Rust DSP -> local monitor output.
- **External integration:** optional device/OS-specific adapter; default status is unsupported unless a concrete implementation is detected and verified.

No feature may claim global compatibility based solely on an overlay, accessibility service or Shizuku connection.
