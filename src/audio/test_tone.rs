use std::f32::consts::PI;

pub struct TestToneGenerator {
    sample_rate: u32,
    remaining_frames: usize,
    total_frames: usize,
    phase: f32,
}

impl TestToneGenerator {
    pub fn new(sample_rate: u32, duration_ms: u32) -> Self {
        let total = ((sample_rate as u64 * duration_ms as u64) / 1000) as usize;
        Self {
            sample_rate: sample_rate.max(8_000),
            remaining_frames: total,
            total_frames: total.max(1),
            phase: 0.0,
        }
    }

    pub fn is_finished(&self) -> bool {
        self.remaining_frames == 0
    }

    pub fn generate_stereo(&mut self, frames: usize, out: &mut Vec<f32>) -> usize {
        out.clear();
        let count = frames.min(self.remaining_frames);
        out.reserve(count * 2);

        let sr = self.sample_rate as f32;
        for _ in 0..count {
            let elapsed = self.total_frames - self.remaining_frames;
            let progress = (elapsed as f32) / (self.total_frames as f32);

            let freq = if progress < 0.33 {
                440.0
            } else if progress < 0.66 {
                554.37
            } else {
                659.25
            };

            let env = if progress < 0.05 {
                progress / 0.05
            } else if progress > 0.90 {
                (1.0 - progress) / 0.10
            } else {
                1.0
            };

            let sample = (self.phase * 2.0 * PI).sin() * 0.25 * env;
            self.phase = (self.phase + freq / sr) % 1.0;

            out.push(sample);
            out.push(sample);
            self.remaining_frames -= 1;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_expected_duration_and_stops() {
        let mut gen = TestToneGenerator::new(44_100, 100);
        let mut buf = Vec::new();
        let mut total = 0;
        while !gen.is_finished() {
            total += gen.generate_stereo(352, &mut buf);
        }
        assert_eq!(total, 4_410);
        assert!(gen.is_finished());
    }
}
