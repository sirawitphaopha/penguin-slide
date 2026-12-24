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

#[cfg(test)]
mod tests {
    use super::super::gauge::{loudest, power, share_above};
    use super::*;

    #[test]
    fn a_clink_rings_at_its_note_and_dies() {
        let c = clink(1_450.0, 34.0, 0.4);
        assert!((loudest(&c) - 1_450.0).abs() < 40.0);
        assert!(power(&c, 0.0, 0.05) > power(&c, 0.2, 0.38) * 20.0);
    }

    #[test]
    fn a_thump_drops_down_low() {
        let t = thump(190.0, 62.0, 9.0, 0.5);
        assert!(share_above(&t, 400.0) < 0.02);
        let late = &t[t.len() / 2..];
        assert!((loudest(late) - 62.0).abs() < 16.0, "{}", loudest(late));
    }

    #[test]
    fn a_hiss_sits_where_it_is_told_and_obeys_the_volume() {
        let mut r = Rng::new(3);
        let h = hiss(1.0, 4.0, &mut r, |t| {
            (2_400.0, if t < 0.5 { 1.0 } else { 0.0 })
        });
        assert!((loudest(&h) - 2_400.0).abs() < 500.0);
        assert!(power(&h, 0.6, 1.0) < 1e-6);
    }

    #[test]
    fn a_honk_bends_the_way_it_is_asked() {
        // นับรอบคลื่นฟันเลื่อยจากช่วงต้นกับช่วงท้าย
        let turns = |v: &[f32]| v.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        let up = honk(300.0, 900.0, 0.6);
        let down = honk(900.0, 300.0, 0.6);
        let third = up.len() / 3;
        assert!(turns(&up[..third]) < turns(&up[third * 2..]));
        assert!(turns(&down[..third]) > turns(&down[third * 2..]));
    }
}
