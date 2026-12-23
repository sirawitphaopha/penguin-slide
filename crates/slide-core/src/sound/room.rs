//! ห้องก้อง ทำให้เสียงแห้งฟังเหมือนอยู่กลางลานหิมะกว้าง

use super::{Clip, RATE};

const COMBS: [usize; 6] = [1_116, 1_188, 1_277, 1_356, 1_422, 1_491];
const PASSES: [usize; 3] = [556, 441, 341];
/// ความยาวข้างบนวัดที่ 44.1 kHz
const TUNED: f32 = 44_100.0;

struct Line {
    data: Vec<f32>,
    at: usize,
    dull: f32,
}

impl Line {
    fn new(length: usize) -> Self {
        let n = (length as f32 * RATE as f32 / TUNED) as usize;
        Self {
            data: vec![0.0; n.max(1)],
            at: 0,
            dull: 0.0,
        }
    }
    fn swap(&mut self, x: f32) -> f32 {
        let old = std::mem::replace(&mut self.data[self.at], x);
        self.at = (self.at + 1) % self.data.len();
        old
    }
    fn peek(&self) -> f32 {
        self.data[self.at]
    }
}

fn soak(dry: &[f32], spread: usize, tail: f32) -> Vec<f32> {
    let mut combs: Vec<Line> = COMBS.iter().map(|&n| Line::new(n + spread)).collect();
    let mut passes: Vec<Line> = PASSES.iter().map(|&n| Line::new(n + spread)).collect();
    dry.iter()
        .map(|&x| {
            let mut sum = 0.0;
            for c in &mut combs {
                let out = c.peek();
                c.dull = out * 0.68 + c.dull * 0.32;
                let back = x * 0.05 + c.dull * tail;
                c.swap(back);
                sum += out;
            }
            for p in &mut passes {
                let old = p.peek();
                p.swap(sum + old * 0.5);
                sum = old - sum;
            }
            sum
        })
        .collect()
}

/// ผสมเสียงก้อง `wet` คือสัดส่วน `tail` คือหางยาวแค่ไหน 0 ถึง 0.95
///
/// `around` เป็นจริงเมื่อเสียงวนซ้ำ หางของท้ายเพลงจะไปทบที่ต้นเพลง
pub(super) fn room(clip: &mut Clip, wet: f32, tail: f32, around: bool) {
    let n = clip.left.len();
    for (ear, spread) in [(&mut clip.left, 0), (&mut clip.right, 23)] {
        // รอบแรกอุ่นห้องไว้ รอบสองคือเสียงที่ใช้จริง
        let fed: Vec<f32> = if around {
            ear.iter().chain(ear.iter()).copied().collect()
        } else {
            ear.clone()
        };
        let soaked = soak(&fed, spread, tail);
        let from = if around { n } else { 0 };
        for (dry, wetter) in ear.iter_mut().zip(soaked.iter().skip(from)) {
            *dry += wetter * wet;
        }
    }
}
