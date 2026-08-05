use super::effects::{Gain, NoiseGate, ThreeBandEq};

pub struct AudioEngine {
    gain: Gain,
    noise_gate: NoiseGate,
    eq: ThreeBandEq,
}

impl AudioEngine {
    pub fn new(
        sample_rate: f32,
        boost_db: f32,
        gate_db: f32,
        low_db: f32,
        mid_db: f32,
        high_db: f32,
    ) -> Self {
        Self {
            gain: Gain::new(boost_db),
            noise_gate: NoiseGate::new(gate_db, sample_rate),
            eq: ThreeBandEq::new(sample_rate, low_db, mid_db, high_db),
        }
    }

    #[inline(always)]
    pub fn process_sample(&mut self, sample: f32) -> f32 {
        // Pipeline: Gain -> Noise Gate -> 3-Band EQ -> Soft Limiter
        let gated = self.noise_gate.process(sample);
        let boosted = self.gain.process(gated);
        let eqed = self.eq.process(boosted);
        eqed.clamp(-1.0, 1.0)
    }
}