//! เครื่องดนตรีและตัวกรองพื้นฐาน

use super::{RATE, samples};
use crate::rng::Rng;
use std::f32::consts::TAU;

/// เสียงซ่า -1 ถึง 1
pub(super) fn noise(rng: &mut Rng) -> f32 {
    rng.unit() * 2.0 - 1.0
}

/// ความถี่ของโน้ต MIDI ทศนิยมได้
pub(super) fn pitch(midi: f32) -> f32 {
    440.0 * ((midi - 69.0) / 12.0).exp2()
}

/// ตัวกรองสองขั้ว ปรับความถี่ได้ทุกตัวอย่าง
#[derive(Default)]
pub(super) struct Filter {
    low: f32,
    band: f32,
}

impl Filter {
    fn step(&mut self, x: f32, hz: f32, q: f32) -> (f32, f32) {
        let g = (std::f32::consts::PI * hz.clamp(20.0, RATE as f32 * 0.45) / RATE as f32).tan();
        let k = 1.0 / q.max(0.3);
        let a = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.low;
        let v1 = a * self.band + g * a * v3;
        let v2 = self.low + g * v1;
        self.band = 2.0 * v1 - self.band;
        self.low = 2.0 * v2 - self.low;
        (v2, v1 * k)
    }
    /// เหลือเสียงต่ำ
    pub(super) fn low(&mut self, x: f32, hz: f32, q: f32) -> f32 {
        self.step(x, hz, q).0
    }
    /// เหลือช่วงกลางรอบความถี่นั้น
    pub(super) fn band(&mut self, x: f32, hz: f32, q: f32) -> f32 {
        self.step(x, hz, q).1
    }
}

/// วาดคลื่นยาว `seconds` จากฟังก์ชันของเวลา ต้นกับท้ายจางให้ ไม่มีเสียงแป๊ะ
pub(super) fn draw(seconds: f32, mut wave: impl FnMut(f32) -> f32) -> Vec<f32> {
    let n = samples(seconds);
    let (rise, fall) = (samples(0.002).max(1), samples(0.012).max(1));
    (0..n)
        .map(|i| {
            let edge = (i as f32 / rise as f32).min((n - 1 - i) as f32 / fall as f32);
            wave(i as f32 / RATE as f32) * edge.min(1.0)
        })
        .collect()
}

/// กล่องดนตรี ใส กังวาน
pub(super) fn chime(midi: f32, seconds: f32) -> Vec<f32> {
    let f = pitch(midi);
    // โน้ตสูงดับเร็วกว่าโน้ตต่ำเหมือนแผ่นโลหะจริง
    let fade = 1.5 + (midi - 60.0).max(0.0) * 0.045;
    draw(seconds, |t| {
        (TAU * f * t).sin() * (-fade * t).exp() * 0.72
            + (TAU * f * 2.003 * t).sin() * (-fade * 1.9 * t).exp() * 0.16
            + (TAU * f * 4.02 * t).sin() * (-fade * 4.5 * t).exp() * 0.15
            + (TAU * f * 6.8 * t).sin() * (-fade * 12.0 * t).exp() * 0.05
    })
}

/// ฮาร์ปนุ่ม ใช้เดินคอร์ด
pub(super) fn harp(midi: f32, seconds: f32) -> Vec<f32> {
    let f = pitch(midi);
    draw(seconds, |t| {
        (1..=5)
            .map(|h| {
                let h = h as f32;
                (TAU * f * h * t).sin() * (-(1.9 + h * 1.5) * t).exp() / (h * h * 0.9)
            })
            .sum::<f32>()
            * 0.6
    })
}

/// พื้นเสียงอุ่น เข้าช้าออกช้า
pub(super) fn pad(midi: f32, seconds: f32) -> Vec<f32> {
    let f = pitch(midi);
    draw(seconds, |t| {
        let swell = (t / 1.1).min(1.0).min((seconds - t) / 1.3).max(0.0);
        let swell = swell * swell * (3.0 - 2.0 * swell);
        let voice = |cents: f32| {
            let p = TAU * f * (cents / 1200.0).exp2() * t;
            p.sin() + (2.0 * p).sin() * 0.22 + (3.0 * p).sin() * 0.07
        };
        (voice(-5.0) + voice(5.0) + voice(0.0) * 0.6) * 0.3 * swell
    })
}

/// เบสกลม ๆ
pub(super) fn bass(midi: f32, seconds: f32) -> Vec<f32> {
    let f = pitch(midi);
    draw(seconds, |t| {
        let p = TAU * f * t;
        (p.sin() + (2.0 * p).sin() * 0.25 * (-5.0 * t).exp())
            * (t / 0.02).min(1.0)
            * (-1.3 * t).exp()
    })
}

/// แปรงหิมะ ใช้เคาะจังหวะเบา ๆ
pub(super) fn brush(seconds: f32, hz: f32, rng: &mut Rng) -> Vec<f32> {
    let mut f = Filter::default();
    draw(seconds, |t| {
        f.band(noise(rng), hz, 0.8) * (t / 0.015).min(1.0) * (-t * 5.0 / seconds).exp()
    })
}
