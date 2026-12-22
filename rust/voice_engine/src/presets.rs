//! Starter effect profiles. These are not trained voice identities or guaranteed gender conversion.

use crate::EngineConfig;

#[derive(Clone, Copy, Debug)]
pub struct VoicePreset {
    pub id: &'static str,
    pub name_id: &'static str,
    pub name_en: &'static str,
    pub config: EngineConfig,
}

const fn profile(
    id: &'static str, name_id: &'static str, name_en: &'static str,
    input_gain: f32, output_gain: f32, lowpass_hz: f32, delay_mix: f32, delay_ms: f32,
) -> VoicePreset {
    VoicePreset {
        id, name_id, name_en,
        config: EngineConfig { sample_rate: 48_000.0, input_gain, output_gain, lowpass_hz, delay_mix, delay_ms },
    }
}

pub const PRESETS: [VoicePreset; 30] = [
    profile("clean", "Jernih", "Clean", 1.0, 1.0, 18000.0, 0.0, 100.0),
    profile("warm", "Hangat", "Warm", 1.0, 1.0, 6500.0, 0.0, 100.0),
    profile("bright", "Cerah", "Bright", 1.0, 1.0, 15000.0, 0.0, 100.0),
    profile("deep", "Dalam", "Deep tone", 1.0, 1.0, 3200.0, 0.0, 100.0),
    profile("radio", "Radio", "Radio", 1.0, 1.0, 3800.0, 0.0, 100.0),
    profile("telephone", "Telepon", "Telephone", 1.0, 1.0, 2800.0, 0.0, 100.0),
    profile("underwater", "Dalam air", "Underwater", 1.0, 1.0, 900.0, 0.12, 180.0),
    profile("cave", "Gua", "Cave", 1.0, 0.9, 7000.0, 0.35, 260.0),
    profile("small-room", "Ruangan kecil", "Small room", 1.0, 1.0, 9000.0, 0.12, 70.0),
    profile("large-hall", "Aula", "Large hall", 1.0, 0.9, 11000.0, 0.42, 320.0),
    profile("robot", "Robot", "Robot-like", 1.0, 1.0, 5000.0, 0.08, 35.0),
    profile("distant", "Jauh", "Distant", 0.8, 1.0, 2200.0, 0.1, 150.0),
    profile("muffled", "Redam", "Muffled", 1.0, 1.0, 1200.0, 0.0, 100.0),
    profile("crisp", "Tajam", "Crisp", 1.0, 1.0, 17000.0, 0.0, 100.0),
    profile("broadcast", "Siaran", "Broadcast", 1.0, 0.9, 8000.0, 0.02, 90.0),
    profile("echo-light", "Gema ringan", "Light echo", 1.0, 0.9, 12000.0, 0.18, 110.0),
    profile("echo-strong", "Gema kuat", "Strong echo", 1.0, 0.85, 10000.0, 0.45, 220.0),
    profile("megaphone", "Megafon", "Megaphone", 1.0, 1.0, 4200.0, 0.04, 45.0),
    profile("vintage", "Klasik", "Vintage", 1.0, 1.0, 4800.0, 0.0, 100.0),
    profile("soft", "Lembut", "Soft", 0.8, 1.0, 7500.0, 0.0, 100.0),
    profile("sharp", "Kuat", "Sharp", 1.1, 0.9, 13000.0, 0.0, 100.0),
    profile("hollow", "Bergema", "Hollow", 1.0, 1.0, 3600.0, 0.22, 170.0),
    profile("dark", "Gelap", "Dark", 1.0, 1.0, 1800.0, 0.0, 100.0),
    profile("airy", "Ringan", "Airy", 1.0, 1.0, 16000.0, 0.0, 100.0),
    profile("stage", "Panggung", "Stage", 1.0, 0.9, 10000.0, 0.28, 190.0),
    profile("studio", "Studio", "Studio", 1.0, 1.0, 16000.0, 0.0, 100.0),
    profile("comms", "Komunikasi", "Comms", 1.0, 1.0, 5000.0, 0.0, 100.0),
    profile("dream", "Mimpi", "Dream", 0.9, 0.95, 9000.0, 0.30, 240.0),
    profile("lofi", "Lo-fi", "Lo-fi", 1.0, 1.0, 2400.0, 0.08, 90.0),
    profile("night", "Malam", "Night", 0.9, 1.0, 3400.0, 0.0, 100.0),
];

pub fn presets() -> &'static [VoicePreset] { &PRESETS }

pub fn preset_by_id(id: &str) -> Option<&'static VoicePreset> {
    PRESETS.iter().find(|preset| preset.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_thirty_profiles() { assert_eq!(presets().len(), 30); }

    #[test]
    fn ids_are_unique() {
        for (i, preset) in PRESETS.iter().enumerate() {
            assert!(!PRESETS[..i].iter().any(|other| other.id == preset.id));
        }
    }
}
