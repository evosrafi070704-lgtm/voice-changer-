//! Platform-independent mono PCM DSP engine.
//! All scratch/delay memory is allocated in VoiceEngine::new; process() allocates nothing.
//! Pitch shifting uses two cross-faded variable-delay grains. This is a practical
//! real-time effect, not a studio-grade phase-vocoder or formant-preserving shifter.

pub mod jni_bridge;

pub mod presets;

#[derive(Clone, Copy, Debug)]
pub struct EngineConfig {
    pub sample_rate: f32,
    pub input_gain: f32,
    pub output_gain: f32,
    pub lowpass_hz: f32,
    pub delay_mix: f32,
    pub delay_ms: f32,
    pub pitch_semitones: f32,
    /// Broad spectral tilt in dB; this is NOT true vocal-tract formant shifting.
    pub spectral_tilt_db: f32,
    pub noise_gate_threshold: f32,
    pub eq_low_db: f32,
    pub eq_mid_db: f32,
    pub eq_high_db: f32,
    pub reverb_mix: f32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000.0, input_gain: 1.0, output_gain: 1.0,
            lowpass_hz: 18_000.0, delay_mix: 0.0, delay_ms: 120.0,
            pitch_semitones: 0.0, spectral_tilt_db: 0.0,
            noise_gate_threshold: 0.0, eq_low_db: 0.0, eq_mid_db: 0.0,
            eq_high_db: 0.0, reverb_mix: 0.0,
        }
    }
}

struct DelayLine { data: Vec<f32>, index: usize }
impl DelayLine {
    fn new(length: usize) -> Self { Self { data: vec![0.0; length.max(2)], index: 0 } }
    fn read_delay(&self, delay: f32) -> f32 {
        let len = self.data.len() as f32;
        let pos = (self.index as f32 - delay).rem_euclid(len);
        let a = pos.floor() as usize;
        let b = (a + 1) % self.data.len();
        let frac = pos - a as f32;
        self.data[a] + (self.data[b] - self.data[a]) * frac
    }
    fn push(&mut self, value: f32) {
        self.data[self.index] = value;
        self.index = (self.index + 1) % self.data.len();
    }
    fn clear(&mut self) { self.data.fill(0.0); self.index = 0; }
}

pub struct VoiceEngine {
    config: EngineConfig,
    lowpass_state: f32,
    low_band_state: f32,
    mid_band_state: f32,
    gate_envelope: f32,
    echo: DelayLine,
    pitch: DelayLine,
    pitch_phase: f32,
    reverb_a: DelayLine,
    reverb_b: DelayLine,
    reverb_c: DelayLine,
}

impl VoiceEngine {
    pub fn new(config: EngineConfig) -> Self {
        let sr = config.sample_rate.clamp(8_000.0, 192_000.0);
        Self {
            config,
            lowpass_state: 0.0, low_band_state: 0.0, mid_band_state: 0.0,
            gate_envelope: 0.0,
            echo: DelayLine::new((sr * 0.75) as usize),
            pitch: DelayLine::new((sr * 0.14) as usize),
            pitch_phase: 0.0,
            reverb_a: DelayLine::new((sr * 0.0297) as usize),
            reverb_b: DelayLine::new((sr * 0.0371) as usize),
            reverb_c: DelayLine::new((sr * 0.0411) as usize),
        }
    }

    /// Atomically replace parameters at an audio-block boundary by calling between blocks.
    /// Delay memory is retained; changing sample_rate requires constructing a new engine.
    pub fn set_config(&mut self, config: EngineConfig) { self.config = config; }
    pub fn config(&self) -> EngineConfig { self.config }

    /// Process mono f32 PCM in place. The caller must keep the slice and engine alive
    /// for the whole audio callback. No locks, I/O or heap allocation occur here.
    pub fn process(&mut self, samples: &mut [f32]) {
        let c = self.config;
        let sr = c.sample_rate.clamp(8_000.0, 192_000.0);
        let cutoff = c.lowpass_hz.clamp(20.0, sr * 0.49);
        let lp_alpha = 1.0 - (-2.0 * core::f32::consts::PI * cutoff / sr).exp();
        let low_alpha = 1.0 - (-2.0 * core::f32::consts::PI * 250.0 / sr).exp();
        let mid_alpha = 1.0 - (-2.0 * core::f32::consts::PI * 2_500.0 / sr).exp();
        let echo_delay = (c.delay_ms.clamp(1.0, 700.0) * sr / 1_000.0)
            .clamp(1.0, (self.echo.data.len() - 1) as f32);
        let echo_mix = c.delay_mix.clamp(0.0, 0.8);
        let reverb_mix = c.reverb_mix.clamp(0.0, 0.75);
        let pitch_ratio = 2.0_f32.powf(c.pitch_semitones.clamp(-12.0, 12.0) / 12.0);
        let pitch_active = (pitch_ratio - 1.0).abs() > 0.001;
        let pitch_min = sr * 0.020;
        let pitch_range = (sr * 0.080).min((self.pitch.data.len() - 2) as f32).max(2.0);
        let phase_step = ((pitch_ratio - 1.0).abs() / pitch_range).min(0.02);
        let low_gain = db_to_gain(c.eq_low_db.clamp(-12.0, 12.0));
        let mid_gain = db_to_gain(c.eq_mid_db.clamp(-12.0, 12.0));
        let high_gain = db_to_gain(c.eq_high_db.clamp(-12.0, 12.0));
        let tilt = db_to_gain(c.spectral_tilt_db.clamp(-9.0, 9.0));
        let gate_threshold = c.noise_gate_threshold.clamp(0.0, 0.25);

        for sample in samples.iter_mut() {
            let input = (*sample * c.input_gain.clamp(0.0, 4.0)).clamp(-1.0, 1.0);

            // Lightweight envelope gate with attack/release smoothing.
            let abs = input.abs();
            let coeff = if abs > self.gate_envelope { 0.25 } else { 0.004 };
            self.gate_envelope += coeff * (abs - self.gate_envelope);
            let gate = if gate_threshold <= 0.0001 { 1.0 } else {
                ((self.gate_envelope - gate_threshold * 0.5) / (gate_threshold * 1.5)).clamp(0.0, 1.0)
            };
            let gated = input * gate;

            // Three-band tone control and broad spectral tilt (not formant shifting).
            self.low_band_state += low_alpha * (gated - self.low_band_state);
            self.mid_band_state += mid_alpha * (gated - self.mid_band_state);
            let low = self.low_band_state;
            let mid = self.mid_band_state - low;
            let high = gated - self.mid_band_state;
            let eq = low * low_gain + mid * mid_gain + high * high_gain;
            let tilted = self.low_band_state + (eq - self.low_band_state) * tilt;

            self.lowpass_state += lp_alpha * (tilted - self.lowpass_state);
            let mut dry = self.lowpass_state;

            if pitch_active {
                // Two overlapping grains prevent a hard discontinuity at the delay wrap.
                self.pitch.push(dry);
                let p1 = self.pitch_phase;
                let p2 = (p1 + 0.5).fract();
                let w1 = (0.5 - 0.5 * (2.0 * core::f32::consts::PI * p1).cos()).sqrt();
                let w2 = (0.5 - 0.5 * (2.0 * core::f32::consts::PI * p2).cos()).sqrt();
                let d1 = pitch_min + p1 * pitch_range;
                let d2 = pitch_min + p2 * pitch_range;
                dry = (self.pitch.read_delay(d1) * w1 + self.pitch.read_delay(d2) * w2)
                    / (w1 + w2).max(0.0001);
                self.pitch_phase = (self.pitch_phase + phase_step).fract();
            } else {
                self.pitch.push(dry);
                self.pitch_phase = 0.0;
            }

            let echo = self.echo.read_delay(echo_delay);
            self.echo.push(dry + echo * 0.28);
            let echoed = dry + echo * echo_mix;

            let rv_a = self.reverb_a.read_delay((sr * 0.0297).min((self.reverb_a.data.len()-1) as f32));
            let rv_b = self.reverb_b.read_delay((sr * 0.0371).min((self.reverb_b.data.len()-1) as f32));
            let rv_c = self.reverb_c.read_delay((sr * 0.0411).min((self.reverb_c.data.len()-1) as f32));
            self.reverb_a.push(echoed + rv_a * 0.68);
            self.reverb_b.push(echoed + rv_b * 0.64);
            self.reverb_c.push(echoed + rv_c * 0.60);
            let room = (rv_a + rv_b + rv_c) / 3.0;
            *sample = ((echoed * (1.0 - reverb_mix)) + room * reverb_mix)
                .mul_add(c.output_gain.clamp(0.0, 4.0), 0.0).clamp(-1.0, 1.0);
        }
    }

    pub fn reset(&mut self) {
        self.lowpass_state = 0.0;
        self.low_band_state = 0.0;
        self.mid_band_state = 0.0;
        self.gate_envelope = 0.0;
        self.echo.clear(); self.pitch.clear();
        self.reverb_a.clear(); self.reverb_b.clear(); self.reverb_c.clear();
        self.pitch_phase = 0.0;
    }
}

fn db_to_gain(db: f32) -> f32 { 10.0_f32.powf(db / 20.0) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn silence_stays_silent() {
        let mut e = VoiceEngine::new(EngineConfig::default());
        let mut x = [0.0; 512]; e.process(&mut x);
        assert!(x.iter().all(|v| *v == 0.0));
    }
    #[test] fn output_is_finite_and_bounded() {
        let mut e = VoiceEngine::new(EngineConfig { reverb_mix: 0.7, delay_mix: 0.7, ..Default::default() });
        let mut x = [2.0; 4096]; e.process(&mut x);
        assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
    }
    #[test] fn gate_reduces_quiet_input() {
        let mut e = VoiceEngine::new(EngineConfig { noise_gate_threshold: 0.08, ..Default::default() });
        let mut x = [0.001; 2048]; e.process(&mut x);
        assert!(x.iter().skip(100).all(|v| v.abs() < 0.0001));
    }
    #[test] fn pitch_setting_changes_processed_signal() {
        let mut plain = VoiceEngine::new(EngineConfig::default());
        let mut shifted = VoiceEngine::new(EngineConfig { pitch_semitones: 7.0, ..Default::default() });
        let source: Vec<f32> = (0..12_000).map(|i| (i as f32 * 440.0 * 2.0 * core::f32::consts::PI / 48_000.0).sin()).collect();
        let mut a = source.clone(); let mut b = source;
        plain.process(&mut a); shifted.process(&mut b);
        let difference: f32 = a.iter().zip(b.iter()).map(|(x,y)| (x-y).abs()).sum();
        assert!(difference > 10.0);
    }
    #[test] fn reset_clears_state() {
        let mut e = VoiceEngine::new(EngineConfig::default());
        let mut x = [0.5; 128]; e.process(&mut x); e.reset();
        let mut z = [0.0; 128]; e.process(&mut z);
        assert!(z.iter().all(|v| *v == 0.0));
    }
    #[test] fn runtime_config_can_change_without_rebuilding() {
        let mut e = VoiceEngine::new(EngineConfig::default());
        e.set_config(EngineConfig { delay_mix: 0.2, ..Default::default() });
        assert!((e.config().delay_mix - 0.2).abs() < f32::EPSILON);
    }
}
