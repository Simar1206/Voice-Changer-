pub struct Gain {
    multiplier:f32
}

impl Gain {
    pub fn new(gain_db:f32) -> Self{
        Self {
            multiplier :10.0f32.powf(gain_db/20.0),
        }
    }

    #[inline(always)]
    pub fn process(&self, sample:f32) ->f32 {
        sample * self.multiplier
    }
}