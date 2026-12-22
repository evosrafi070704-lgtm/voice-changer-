//! Thirty parameter presets for the implemented effects engine.
//! Pitch is a grain-based pitch effect. "Formant" is intentionally represented
//! as broad spectral tilt until a dedicated formant-preserving algorithm exists.
use crate::EngineConfig;

#[derive(Clone, Copy, Debug)]
pub struct VoicePreset {
    pub id: &'static str, pub name_id: &'static str, pub name_en: &'static str,
    pub config: EngineConfig,
}
const fn p(id: &'static str, idn: &'static str, en: &'static str, pitch: f32, low: f32,
    delay: f32, delay_ms: f32, reverb: f32, tilt: f32) -> VoicePreset {
    VoicePreset { id, name_id: idn, name_en: en, config: EngineConfig {
        sample_rate: 48_000.0, input_gain: 1.0, output_gain: 0.9, lowpass_hz: low,
        delay_mix: delay, delay_ms, pitch_semitones: pitch, spectral_tilt_db: tilt,
        noise_gate_threshold: 0.008, eq_low_db: 0.0, eq_mid_db: 0.0,
        eq_high_db: 0.0, reverb_mix: reverb,
    }}
}
pub const PRESETS: [VoicePreset; 30] = [
 p("clean","Jernih","Clean",0.0,18000.0,0.0,100.0,0.0,0.0),
 p("warm","Hangat","Warm",0.0,7500.0,0.0,100.0,0.0,-1.5),
 p("bright","Cerah","Bright",0.0,18000.0,0.0,100.0,0.0,2.0),
 p("female-bright","Nada tinggi","Bright pitch",5.0,16000.0,0.0,100.0,0.0,1.0),
 p("female-soft","Lembut tinggi","Soft high pitch",3.0,10000.0,0.0,100.0,0.05,1.5),
 p("male-deep","Nada rendah","Low pitch", -5.0,7000.0,0.0,100.0,0.0,-2.0),
 p("deep","Dalam","Deep", -7.0,4200.0,0.0,100.0,0.0,-3.0),
 p("high","Tinggi","High pitch",8.0,15000.0,0.0,100.0,0.0,1.0),
 p("cartoon","Kartun","Cartoon",7.0,12000.0,0.05,55.0,0.0,1.0),
 p("robot","Robot","Robot",0.0,5200.0,0.12,32.0,0.0,0.0),
 p("radio","Radio","Radio",0.0,3600.0,0.0,100.0,0.0,-1.0),
 p("telephone","Telepon","Telephone",0.0,2800.0,0.0,100.0,0.0,0.0),
 p("alien","Alien","Alien",5.0,9000.0,0.18,85.0,0.12,1.0),
 p("cave","Gua","Cave",0.0,7500.0,0.38,250.0,0.4,0.0),
 p("echo-light","Gema ringan","Light echo",0.0,14000.0,0.18,110.0,0.08,0.0),
 p("echo-strong","Gema kuat","Strong echo",0.0,11000.0,0.48,230.0,0.25,0.0),
 p("underwater","Dalam air","Underwater",0.0,1000.0,0.12,180.0,0.35,-1.0),
 p("small-room","Ruangan kecil","Small room",0.0,10000.0,0.08,65.0,0.18,0.0),
 p("hall","Aula","Large hall",0.0,12000.0,0.22,280.0,0.55,0.0),
 p("megaphone","Megafon","Megaphone",0.0,4300.0,0.04,45.0,0.0,0.0),
 p("distant","Jauh","Distant", -2.0,2300.0,0.12,150.0,0.1,-2.0),
 p("muffled","Redam","Muffled",0.0,1300.0,0.0,100.0,0.0,-2.0),
 p("crisp","Tajam","Crisp",0.0,17000.0,0.0,100.0,0.0,2.5),
 p("broadcast","Siaran","Broadcast",0.0,9000.0,0.02,90.0,0.08,1.0),
 p("vintage","Klasik","Vintage", -1.0,4800.0,0.0,100.0,0.08,-1.5),
 p("soft","Halus","Soft",0.0,8000.0,0.0,100.0,0.12,-0.5),
 p("hollow","Kosong","Hollow",0.0,3700.0,0.22,170.0,0.25,-1.0),
 p("airy","Ringan","Airy",2.0,16000.0,0.0,100.0,0.08,2.0),
 p("lofi","Lo-fi","Lo-fi",0.0,2500.0,0.08,90.0,0.08,-1.5),
 p("custom-flat","Kustom","Custom flat",0.0,18000.0,0.0,100.0,0.0,0.0),
];
pub fn presets() -> &'static [VoicePreset] { &PRESETS }
pub fn preset_by_id(id: &str) -> Option<&'static VoicePreset> { PRESETS.iter().find(|v| v.id == id) }

#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn has_thirty_profiles() { assert_eq!(presets().len(), 30); }
 #[test] fn ids_are_unique() {
  for (i,v) in PRESETS.iter().enumerate() { assert!(!PRESETS[..i].iter().any(|x| x.id == v.id)); }
 }
 #[test] fn every_profile_has_valid_levels() {
  for v in PRESETS { assert!((0.0..=0.8).contains(&v.config.delay_mix)); }
 }
}
