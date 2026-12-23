//! เพลงและเสียงประกอบ สังเคราะห์จากสูตรล้วน ไม่ใช้ไฟล์เสียงของใคร
//!
//! ทุกเสียงเป็นคลื่นช่วง -1 ถึง 1 หน้าเว็บรับไปเล่นอย่างเดียว

mod cues;
mod moves;
mod room;
mod song;
mod taps;
mod tone;
mod voices;

pub use cues::{Cue, cue};
pub use song::song;

use crate::rng::Rng;
use tone::{Filter, noise};

/// จำนวนตัวอย่างต่อวินาทีของทุกเสียง
pub const RATE: u32 = 32_000;

/// เสียงหนึ่งท่อน สองหู
#[derive(Clone, Debug, Default)]
pub struct Clip {
    /// หูซ้าย
    pub left: Vec<f32>,
    /// หูขวา
    pub right: Vec<f32>,
}

impl Clip {
    fn silent(seconds: f32) -> Self {
        let n = samples(seconds);
        Self {
            left: vec![0.0; n],
            right: vec![0.0; n],
        }
    }

    /// ความยาวเป็นวินาที
    #[must_use]
    pub fn seconds(&self) -> f32 {
        self.left.len() as f32 / RATE as f32
    }

    /// วางเสียงเดี่ยวลงที่วินาทีหนึ่ง `pan` -1 ซ้ายสุด 1 ขวาสุด · ส่วนที่เกินปลายวนกลับไปต้น
    fn lay(&mut self, voice: &[f32], at: f32, gain: f32, pan: f32) {
        let total = self.left.len();
        if total == 0 {
            return;
        }
        let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        let (r, l) = angle.sin_cos();
        let start = samples(at);
        for (i, v) in voice.iter().enumerate() {
            let slot = (start + i) % total;
            if let (Some(a), Some(b)) = (self.left.get_mut(slot), self.right.get_mut(slot)) {
                *a += v * gain * l;
                *b += v * gain * r;
            }
        }
    }

    /// ปรับให้ยอดคลื่นสูงเท่า `peak`
    fn level(&mut self, peak: f32) {
        let top = self
            .left
            .iter()
            .chain(&self.right)
            .fold(1e-6_f32, |m, v| m.max(v.abs()));
        for v in self.left.iter_mut().chain(self.right.iter_mut()) {
            *v *= peak / top;
        }
    }
}

fn samples(seconds: f32) -> usize {
    (seconds.max(0.0) * RATE as f32) as usize
}

/// ลมหนาว วนต่อกันได้ไม่มีรอยต่อ หน้าเว็บปรับดังเบาตามหิมะ
#[must_use]
pub fn wind() -> Clip {
    const LONG: f32 = 12.0;
    const FADE: f32 = 2.0;
    let mut clip = Clip::silent(LONG);
    for (side, seed) in [(0, 11), (1, 29)] {
        let mut rng = Rng::new(seed);
        let (mut low, mut whistle) = (Filter::default(), Filter::default());
        let n = samples(LONG + FADE);
        let raw: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let gust = 0.6 + 0.25 * (t * 0.52).sin() + 0.15 * (t * 1.3 + seed as f32).sin();
                let n = noise(&mut rng);
                let body = low.low(n, 300.0 + 260.0 * gust, 0.6);
                let high = whistle.band(n, 620.0 + 330.0 * (t * 0.37 + 1.0).sin(), 9.0);
                (body * 0.9 + high * 0.12) * gust
            })
            .collect();
        // ท้ายค่อย ๆ กลืนเข้าต้น จุดวนจึงไม่กระตุก
        let (total, fade) = (samples(LONG), samples(FADE));
        let ear = if side == 0 {
            &mut clip.left
        } else {
            &mut clip.right
        };
        for (i, out) in ear.iter_mut().enumerate() {
            let here = raw.get(i).copied().unwrap_or(0.0);
            let tail = raw.get(total + i).copied().unwrap_or(0.0);
            let k = (i as f32 / fade as f32).min(1.0);
            *out = here * k.sqrt() + tail * (1.0 - k).sqrt();
        }
    }
    clip.level(0.5);
    clip
}

#[cfg(test)]
mod tests {
    use super::*;

    fn healthy(name: &str, c: &Clip, longest: f32) {
        assert_eq!(c.left.len(), c.right.len(), "{name}");
        assert!(c.seconds() > 0.01 && c.seconds() <= longest, "{name}");
        let all = c.left.iter().chain(&c.right);
        assert!(
            all.clone().all(|v| v.is_finite() && v.abs() <= 1.0),
            "{name}"
        );
        assert!(
            all.fold(0.0_f32, |m, v| m.max(v.abs())) > 0.05,
            "{name} เงียบ"
        );
    }

    #[test]
    fn every_cue_sounds_and_never_clips() {
        for kind in Cue::ALL {
            for variant in 0..3 {
                let c = cue(kind, variant);
                healthy(&format!("{kind:?}"), &c, 4.0);
                // เริ่มกับจบใกล้ศูนย์ ไม่งั้นได้ยินเสียงแป๊ะ
                let ends = [c.left.first(), c.left.last()];
                assert!(ends.iter().flatten().all(|v| v.abs() < 0.06), "{kind:?}");
            }
        }
    }

    #[test]
    fn loops_join_without_a_click() {
        for (name, c) in [("ลม", wind()), ("เพลง", song())] {
            healthy(name, &c, 120.0);
            let jump = (c.left[0] - c.left[c.left.len() - 1]).abs();
            assert!(jump < 0.05, "{name} กระโดด {jump}");
        }
    }
}
