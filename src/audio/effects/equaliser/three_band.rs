use super::biquad::Biquad;

pub struct ThreeBandEq {
    low:Biquad,
    mid:Biquad,
    high:Biquad,
}

impl ThreeBandEq {
    pub fn new(sample_rate:f32,low_db:f32,mid_db:f32,high_db:f32) -> Self {
        Self {
            low:Biquad::low_shelf(sample_rate,250.0,low_db), //bass knob
            mid: Biquad::peaking(sample_rate,1200.0, mid_db,1.0), // midrange knob
            high: Biquad::high_shelf(sample_rate,4000.0,high_db), // treble knob

        }
    }
    #[inline(always)]
    pub fn process(&mut self,sample:f32)->f32 {
        let s = self.low.process(sample); //adjust sample for bass
        let s = self.mid.process(s); //adjust sample for mids
        self.high.process(s) //adjust sample for treble

    }
}