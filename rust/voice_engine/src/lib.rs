//! Small, allocation-free real-time mono PCM effects engine.

pub mod presets;

#[derive(Clone, Copy, Debug)]
pub struct EngineConfig {
    pub sample_rate: f32,
    pub input_gain: f32,
    pub output_gain: f32,
    pub lowpass_hz: f32,
    pub delay_mix: f32,
    pub delay_ms: f32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000.0,
            input_gain: 1.0,
            output_gain: 1.0,
            lowpass_hz: 18_000.0,
            delay_mix: 0.0,
            delay_ms: 120.0,
        }
    }
}

pub struct VoiceEngine {
    config: EngineConfig,
    lowpass_state: f32,
    delay_buffer: Vec<f32>,
    delay_index: usize,
}

impl VoiceEngine {
    pub fn new(config: EngineConfig) -> Self {
        let delay_len = ((config.sample_rate.max(8_000.0) * 0.5) as usize).max(1);
        Self {
            config,
            lowpass_state: 0.0,
            delay_buffer: vec![0.0; delay_len],
            delay_index: 0,
        }
    }

    /// Process mono f32 samples in place. Keep buffers preallocated on the audio thread.
    pub fn process(&mut self, samples: &mut [f32]) {
        let sr = self.config.sample_rate.max(8_000.0);
        let cutoff = self.config.lowpass_hz.clamp(20.0, sr * 0.49);
        let alpha = 1.0 - (-2.0 * core::f32::consts::PI * cutoff / sr).exp();
        let delay_samples = ((self.config.delay_ms.max(1.0) * sr / 1_000.0) as usize)
            .min(self.delay_buffer.len().saturating_sub(1));
        let mix = self.config.delay_mix.clamp(0.0, 0.8);
        for sample in samples {
            let input = (*sample * self.config.input_gain).clamp(-1.0, 1.0);
            self.lowpass_state += alpha * (input - self.lowpass_state);
            let delayed_index = (self.delay_index + self.delay_buffer.len() - delay_samples)
                % self.delay_buffer.len();
            let delayed = self.delay_buffer[delayed_index];
            let output = (self.lowpass_state + delayed * mix) * self.config.output_gain;
            self.delay_buffer[self.delay_index] = self.lowpass_state;
            self.delay_index = (self.delay_index + 1) % self.delay_buffer.len();
            *sample = output.clamp(-1.0, 1.0);
        }
    }

    pub fn reset(&mut self) {
        self.lowpass_state = 0.0;
        self.delay_buffer.fill(0.0);
        self.delay_index = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_stays_silent() {
        let mut engine = VoiceEngine::new(EngineConfig::default());
        let mut data = [0.0; 128];
        engine.process(&mut data);
        assert!(data.iter().all(|x| *x == 0.0));
    }

    #[test]
    fn output_is_bounded() {
        let mut engine = VoiceEngine::new(EngineConfig::default());
        let mut data = [2.0; 128];
        engine.process(&mut data);
        assert!(data.iter().all(|x| x.is_finite() && x.abs() <= 1.0));
    }

    #[test]
    fn reset_clears_filter_state() {
        let mut engine = VoiceEngine::new(EngineConfig::default());
        let mut data = [0.5; 64];
        engine.process(&mut data);
        engine.reset();
        let mut silence = [0.0; 64];
        engine.process(&mut silence);
        assert!(silence.iter().all(|x| *x == 0.0));
    }
}
