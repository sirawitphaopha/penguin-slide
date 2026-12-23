//! เสียงพื้นฐานของของในเกม น้ำแข็งกระทบกัน ตุบ ซ่า เพนกวินร้อง

use super::RATE;
use super::tone::{Filter, draw, noise};
use crate::rng::Rng;
use std::f32::consts::TAU;

/// ของแข็งกระทบกัน ความถี่ไม่ลงตัวแบบแก้วหรือน้ำแข็ง
pub(super) fn clink(hz: f32, fade: f32, seconds: f32) -> Vec<f32> {
    draw(seconds, |t| {
        [(1.0, 1.0), (2.32, 0.6), (4.25, 0.35), (6.63, 0.2)]
            .iter()
            .map(|&(ratio, loud)| {
                (TAU * hz * ratio * t).sin() * loud * (-fade * ratio.sqrt() * t).exp()
            })
            .sum::<f32>()
            * 0.5
    })
}

/// ตุบทึบ ความถี่ตกลง
pub(super) fn thump(from: f32, to: f32, fade: f32, seconds: f32) -> Vec<f32> {
    let mut phase = 0.0;
    let step = 1.0 / RATE as f32;
    draw(seconds, |t| {
        phase += (to + (from - to) * (-t * 26.0).exp()) * step;
        (TAU * phase).sin() * (-fade * t).exp()
    })
}

/// เสียงซ่าที่กรองแล้ว `shape` ให้ (ความถี่, ความดัง) ตามเวลา
pub(super) fn hiss(
    seconds: f32,
    q: f32,
    rng: &mut Rng,
    shape: impl Fn(f32) -> (f32, f32),
) -> Vec<f32> {
    let mut f = Filter::default();
    draw(seconds, |t| {
        let (hz, loud) = shape(t);
        f.band(noise(rng), hz, q) * loud
    })
}

/// เพนกวินร้อง เสียงขึ้นจมูกสั้น ๆ ความถี่งอนขึ้นหรือลง
pub(super) fn honk(from: f32, to: f32, seconds: f32) -> Vec<f32> {
    let mut phase = 0.0;
    let (mut mouth, mut nose) = (Filter::default(), Filter::default());
    let step = 1.0 / RATE as f32;
    draw(seconds, |t| {
        let k = t / seconds;
        let wobble = 1.0 + (TAU * 27.0 * t).sin() * 0.035;
        phase += (from + (to - from) * k) * wobble * step;
        // คลื่นฟันเลื่อยผ่านช่องปากสองช่อง
        let saw = (phase % 1.0) * 2.0 - 1.0;
        let voice = mouth.band(saw, 980.0 + 420.0 * (k * 3.1).sin(), 3.2)
            + nose.band(saw, 2_350.0, 5.0) * 0.4;
        voice * (k * 9.0).min(1.0) * ((1.0 - k) * 4.0).min(1.0)
    })
}
