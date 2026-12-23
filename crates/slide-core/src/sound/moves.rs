//! เสียงของเพนกวินและสิ่งที่เกิดบนกระดาน
//!
//! ทุกตัวคืนเสียงกับความดังยอดคลื่นที่ต้องปรับให้

use super::Clip;
use super::room::room;
use super::tone::{Filter, chime, draw, noise};
use super::voices::{clink, hiss, honk, thump};
use crate::rng::Rng;
use std::f32::consts::TAU;

/// ไถลบนน้ำแข็ง
pub(super) fn slide(bend: f32, r: &mut Rng) -> (Clip, f32) {
    // เสียงซ่ากว้าง ๆ ฟังเป็นลากของสาก จึงให้เสียงแก้วเป็นตัวหลัก ลมเป็นแค่พื้นนุ่ม ๆ
    // ความยาวกับการไหลลงของเสียง หน้าเว็บปรับตามระยะที่ไถลจริง
    const LONG: f32 = 1.8;
    let mut c = Clip::silent(LONG);
    let swell = |t: f32| (t / 0.09).min(1.0) * (1.0 - t / LONG).max(0.0).sqrt();
    for (pan, drift) in [(-0.5, 0.0), (0.5, 1.7)] {
        let glass = draw(LONG, |t| {
            let shimmer = |speed: f32| 0.75 + 0.25 * (TAU * speed * t + drift).sin();
            let tone = |hz: f32| (TAU * (hz * bend + drift) * t).sin();
            (tone(587.0) * 0.55 * shimmer(2.3)
                + tone(880.0) * 0.40 * shimmer(3.1)
                + tone(1_760.0) * 0.07 * shimmer(4.7))
                * swell(t)
        });
        c.lay(&glass, 0.0, 0.42, pan);
        let mut soft = (Filter::default(), Filter::default());
        let air = draw(LONG, |t| {
            let once = soft.0.low(noise(r), 420.0, 0.6);
            soft.1.low(once, 420.0, 0.6) * swell(t)
        });
        c.lay(&air, 0.0, 1.1, pan);
    }
    room(&mut c, 0.25, 0.7, false);
    (c, 0.34)
}

/// ชนหินหรือขอบแล้วหยุด
pub(super) fn thud(bend: f32, r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.4);
    c.lay(&thump(190.0 * bend, 62.0, 17.0, 0.35), 0.0, 1.0, 0.0);
    c.lay(
        &hiss(0.24, 0.7, r, |t| (1_500.0 - 2_800.0 * t, (-t * 21.0).exp())),
        0.004,
        0.75,
        0.0,
    );
    (c, 0.72)
}

/// กดทิศที่ติดอยู่
pub(super) fn stuck(bend: f32) -> (Clip, f32) {
    let mut c = Clip::silent(0.34);
    c.lay(&thump(240.0, 120.0, 26.0, 0.18), 0.0, 0.8, 0.0);
    c.lay(&honk(430.0 * bend, 330.0, 0.16), 0.09, 0.45, 0.0);
    (c, 0.5)
}

/// ผ่านหนาม
pub(super) fn sting(bend: f32, r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.9);
    for i in 0..9 {
        let hz = 1_700.0 + r.unit() * 3_300.0;
        let at = 0.012 * i as f32 + r.unit() * 0.03;
        c.lay(&clink(hz, 15.0, 0.4), at, 0.30, noise(r) * 0.8);
    }
    c.lay(
        &hiss(0.16, 0.7, r, |t| (5_200.0, (-t * 32.0).exp())),
        0.0,
        0.8,
        0.0,
    );
    c.lay(&honk(880.0 * bend, 520.0, 0.24), 0.10, 0.65, 0.0);
    room(&mut c, 0.25, 0.7, false);
    (c, 0.7)
}

/// ตกน้ำ
pub(super) fn splash(r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(1.9);
    c.lay(&thump(260.0, 55.0, 9.0, 0.5), 0.0, 0.8, 0.0);
    let spray = |t: f32| {
        (
            2_600.0 * (-t * 2.1).exp() + 420.0,
            (t / 0.02).min(1.0) * (-t * 4.4).exp(),
        )
    };
    c.lay(&hiss(1.3, 0.6, r, spray), 0.0, 1.0, -0.4);
    c.lay(&hiss(1.3, 0.6, r, spray), 0.02, 1.0, 0.4);
    // ฟองผุดขึ้นมาทีละฟอง เสียงสูงขึ้นเมื่อฟองใกล้ผิวน้ำ
    for i in 0..11 {
        let hz = 260.0 + r.unit() * 420.0;
        let bubble = draw(0.10, |t| {
            (TAU * hz * (t + 6.5 * t * t)).sin() * (-t * 26.0).exp()
        });
        c.lay(
            &bubble,
            0.42 + i as f32 * 0.11 + r.unit() * 0.06,
            0.28,
            noise(r) * 0.6,
        );
    }
    (c, 0.7)
}

/// หัวใจหมด
pub(super) fn faint() -> (Clip, f32) {
    let mut c = Clip::silent(1.7);
    for (i, note) in [69.0, 66.0, 62.0, 57.0].iter().enumerate() {
        c.lay(&chime(*note, 1.0), i as f32 * 0.19, 0.5, 0.0);
    }
    c.lay(&honk(520.0, 240.0, 0.5), 0.10, 0.42, 0.0);
    room(&mut c, 0.5, 0.8, false);
    (c, 0.7)
}

/// ได้ปลา
pub(super) fn win(r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(3.0);
    for (i, note) in [74.0, 78.0, 81.0, 86.0, 90.0].iter().enumerate() {
        c.lay(
            &chime(*note, 1.8),
            i as f32 * 0.095,
            0.42,
            i as f32 * 0.3 - 0.6,
        );
    }
    for note in [62.0, 69.0, 78.0, 86.0] {
        c.lay(&chime(note, 2.0), 0.58, 0.34, 0.0);
    }
    for _ in 0..14 {
        let note = [86.0, 90.0, 93.0, 98.0][r.below(4)];
        c.lay(&chime(note, 0.7), 0.75 + r.unit() * 1.1, 0.07, noise(r));
    }
    for (at, hz) in [(0.62, 620.0), (0.80, 740.0), (0.98, 880.0)] {
        c.lay(&honk(hz, hz * 1.22, 0.13), at, 0.30, 0.0);
    }
    room(&mut c, 0.45, 0.82, false);
    (c, 0.7)
}

/// เพนกวินทัก
pub(super) fn hello(bend: f32) -> (Clip, f32) {
    let mut c = Clip::silent(0.62);
    let hz = 560.0 * bend;
    c.lay(&honk(hz, hz * 1.28, 0.15), 0.0, 0.8, 0.0);
    c.lay(&honk(hz * 1.12, hz * 1.5, 0.22), 0.21, 0.9, 0.0);
    room(&mut c, 0.22, 0.6, false);
    (c, 0.4)
}

/// เพนกวินสะบัดขน
pub(super) fn ruffle(r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(1.0);
    for i in 0..15 {
        let flick = hiss(0.05, 0.8, r, |t| {
            (1_900.0 + 700.0 * (i % 2) as f32, (-t * 55.0).exp())
        });
        let loud = 1.0 - (i as f32 / 15.0 - 0.4).abs();
        c.lay(
            &flick,
            i as f32 * 0.055,
            loud,
            if i % 2 == 0 { -0.6 } else { 0.6 },
        );
    }
    (c, 0.3)
}

/// เพนกวินซอยเท้า
pub(super) fn patter(bend: f32, r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.12);
    c.lay(&thump(340.0 * bend, 190.0, 55.0, 0.07), 0.0, 0.6, 0.0);
    c.lay(
        &hiss(0.05, 0.9, r, |t| (2_400.0, (-t * 85.0).exp())),
        0.0,
        0.8,
        0.0,
    );
    (c, 0.2)
}
