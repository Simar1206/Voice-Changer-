pub struct NoiseGate {
    threshold: f32,
    envelope: f32,
    gate_gain: f32,
    attack_coeff: f32,
    release_coeff: f32,
    hold_samples: u32,
    hold_timer: u32,
}

impl NoiseGate {
    pub fn new(threshold_db: f32, sample_rate: f32) -> Self {
        let threshold = 10.0f32.powf(threshold_db / 20.0);
        let attack_ms = 2.0;
        let release_ms = 50.0;

        Self {
            threshold,
            envelope: 0.0,
            gate_gain: 0.0,
            attack_coeff: (-1.0 / (sample_rate * (attack_ms / 1000.0))).exp(),
            release_coeff: (-1.0 / (sample_rate * (release_ms / 1000.0))).exp(),
            hold_samples: (sample_rate * 0.03) as u32,
            hold_timer: 0,
        }
    }

    #[inline(always)]
    pub fn process(&mut self, sample: f32) -> f32 {
        let abs_sample = sample.abs();

        if abs_sample > self.envelope {
            self.envelope = self.attack_coeff * self.envelope + (1.0 - self.attack_coeff) * abs_sample;
        } else {
            self.envelope = self.release_coeff * self.envelope + (1.0 - self.release_coeff) * abs_sample;
        }

        let above_threshold = self.envelope > self.threshold;

        if above_threshold {
            self.hold_timer = self.hold_samples;
        }

        let target_gain = if above_threshold {
            1.0
        } else if self.hold_timer > 0 {
            self.hold_timer -= 1;
            1.0
        } else {
            0.0
        };

        let coeff = if target_gain > self.gate_gain { self.attack_coeff } else { self.release_coeff };
        self.gate_gain = coeff * self.gate_gain + (1.0 - coeff) * target_gain;

        sample * self.gate_gain
    }
}