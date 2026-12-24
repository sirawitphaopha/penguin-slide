//! เสียงของปุ่ม แผ่นหน้า และหน้าเบื้องหลัง
//!
//! ทุกตัวคืนเสียงกับความดังยอดคลื่นที่ต้องปรับให้

use super::Clip;
use super::room::room;
use super::tone::{chime, draw, noise};
use super::voices::{clink, hiss, thump};
use crate::rng::Rng;
use std::f32::consts::TAU;

/// กดปุ่ม ก้อนน้ำแข็งกระทบกัน
pub(super) fn press(bend: f32, r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.22);
    c.lay(&clink(1_450.0 * bend, 34.0, 0.18), 0.0, 0.5, 0.0);
    c.lay(&thump(320.0, 170.0, 40.0, 0.10), 0.0, 0.5, 0.0);
    c.lay(
        &hiss(0.05, 0.9, r, |t| (4_200.0, (-t * 90.0).exp())),
        0.0,
        0.7,
        0.0,
    );
    (c, 0.5)
}

/// ชี้ปุ่ม
pub(super) fn hover(bend: f32) -> (Clip, f32) {
    let mut c = Clip::silent(0.09);
    c.lay(&clink(2_500.0 * bend, 70.0, 0.08), 0.0, 0.5, 0.0);
    (c, 0.16)
}

/// ก้อนคะแนนไถลมาชน
pub(super) fn clack(bend: f32) -> (Clip, f32) {
    let mut c = Clip::silent(0.3);
    c.lay(&clink(760.0 * bend, 22.0, 0.26), 0.0, 0.7, 0.0);
    c.lay(&thump(210.0, 95.0, 24.0, 0.2), 0.0, 0.9, 0.0);
    (c, 0.7)
}

/// ใบ้
pub(super) fn hint() -> (Clip, f32) {
    let mut c = Clip::silent(1.3);
    c.lay(&chime(81.0, 1.1), 0.0, 0.5, -0.3);
    c.lay(&chime(88.0, 1.1), 0.13, 0.5, 0.3);
    room(&mut c, 0.4, 0.75, false);
    (c, 0.5)
}

/// ย้อน
pub(super) fn undo(r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.42);
    c.lay(
        &hiss(0.36, 1.4, r, |t| {
            (700.0 + 5_200.0 * t, (t * 4.0).min(1.0) * (1.0 - t / 0.36))
        }),
        0.0,
        1.0,
        0.0,
    );
    c.lay(
        &draw(0.3, |t| {
            (TAU * (300.0 * t + 700.0 * t * t)).sin() * t * 3.0 * (1.0 - t / 0.3)
        }),
        0.02,
        0.5,
        0.0,
    );
    (c, 0.42)
}

/// แมพใหม่
pub(super) fn deal(r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(1.2);
    for i in 0..7 {
        let at = i as f32 * 0.052 + r.unit() * 0.02;
        c.lay(
            &clink(620.0 + r.unit() * 900.0, 38.0, 0.16),
            at,
            0.45,
            noise(r) * 0.6,
        );
    }
    for (i, note) in [74.0, 81.0, 85.0].iter().enumerate() {
        c.lay(&chime(*note, 0.8), 0.40 + i as f32 * 0.07, 0.30, 0.0);
    }
    room(&mut c, 0.3, 0.7, false);
    (c, 0.55)
}

/// แผ่นหน้าไถลเข้า
pub(super) fn sheet(r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.95);
    let rush = |t: f32| {
        (
            700.0 + 1_900.0 * (1.0 - t / 0.5).max(0.0),
            (t / 0.05).min(1.0) * (1.0 - t / 0.5).max(0.0),
        )
    };
    c.lay(&hiss(0.5, 0.7, r, rush), 0.0, 0.9, 0.5);
    // ชนขอบแล้วกระเด้ง ตรงจังหวะที่แผ่นหยุดบนจอ
    c.lay(&thump(150.0, 58.0, 15.0, 0.4), 0.41, 1.0, -0.2);
    c.lay(&clink(900.0, 26.0, 0.25), 0.41, 0.25, -0.2);
    (c, 0.55)
}

/// เก็บแมพ ประทับแสตมป์
pub(super) fn stamp(r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.75);
    c.lay(&thump(230.0, 70.0, 20.0, 0.3), 0.0, 1.0, 0.0);
    c.lay(
        &hiss(0.08, 0.8, r, |t| (1_900.0, (-t * 55.0).exp())),
        0.0,
        0.8,
        0.0,
    );
    c.lay(&chime(86.0, 0.6), 0.12, 0.35, 0.2);
    (c, 0.7)
}

/// นำแมพออก
pub(super) fn tear(r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.42);
    for i in 0..12 {
        let snap = hiss(0.03, 0.8, r, |t| (3_000.0, (-t * 110.0).exp()));
        c.lay(
            &snap,
            i as f32 * 0.026,
            0.6 + r.unit() * 0.4,
            i as f32 * 0.12 - 0.7,
        );
    }
    (c, 0.5)
}

/// คัดลอกรหัส
pub(super) fn copy() -> (Clip, f32) {
    let mut c = Clip::silent(0.3);
    c.lay(&clink(1_900.0, 42.0, 0.14), 0.0, 0.5, -0.3);
    c.lay(&clink(2_550.0, 42.0, 0.14), 0.09, 0.5, 0.3);
    (c, 0.4)
}

/// ทำไม่ได้หรือรหัสผิด
pub(super) fn wrong() -> (Clip, f32) {
    let mut c = Clip::silent(0.42);
    for at in [0.0, 0.15] {
        let buzz = draw(0.13, |t| {
            ((TAU * 196.0 * t).sin() + (TAU * 207.0 * t).sin()) * 0.5 * (-t * 7.0).exp()
        });
        c.lay(&buzz, at, 0.8, 0.0);
    }
    (c, 0.42)
}

/// วางหินในหน้าเบื้องหลัง
pub(super) fn rock(bend: f32, r: &mut Rng) -> (Clip, f32) {
    let mut c = Clip::silent(0.3);
    c.lay(&thump(270.0 * bend, 105.0, 24.0, 0.24), 0.0, 1.0, 0.0);
    c.lay(
        &hiss(0.09, 0.9, r, |t| (950.0, (-t * 42.0).exp())),
        0.0,
        0.7,
        0.0,
    );
    (c, 0.5)
}

/// วางหนามหรือหลุมในหน้าเบื้องหลัง
pub(super) fn danger(bend: f32) -> (Clip, f32) {
    let mut c = Clip::silent(0.8);
    c.lay(&clink(1_250.0 * bend, 11.0, 0.7), 0.0, 0.6, 0.0);
    c.lay(&chime(68.0, 0.6), 0.0, 0.4, 0.0);
    (c, 0.45)
}

/// ไล่ทางหนึ่งวง
pub(super) fn ping(variant: u32) -> (Clip, f32) {
    let mut c = Clip::silent(0.7);
    // บันไดเสียงห้าเสียง ยิ่งวงไกลยิ่งสูง
    let scale = [0, 2, 4, 7, 9];
    let v = variant.min(20) as usize;
    let note = 66 + scale[v % 5] + 12 * (v / 5);
    c.lay(&chime(note.min(103) as f32, 0.6), 0.0, 0.6, 0.0);
    (c, 0.36)
}

#[cfg(test)]
mod tests {
    use super::super::gauge::{loudest, power, share_above};
    use super::*;

    #[test]
    fn buttons_answer_at_once() {
        let r = &mut Rng::new(1);
        for (name, c) in [
            ("กด", press(1.0, r).0),
            ("ชี้", hover(1.0).0),
            ("คัดลอก", copy().0),
            ("ประทับ", stamp(r).0),
            ("ชน", clack(1.0).0),
        ] {
            assert!(power(&c.left, 0.0, 0.03) > 0.01, "{name} ต้องดังทันทีที่กด");
            assert!(c.seconds() < 0.8, "{name}");
        }
    }

    #[test]
    fn a_sheet_lands_when_it_stops_on_screen() {
        let (c, _) = sheet(&mut Rng::new(1));
        // แผ่นหยุดบนจอที่ 0.41 วินาที เสียงทึบต้องมาตรงนั้น
        assert!(power(&c.right, 0.41, 0.47) > power(&c.right, 0.34, 0.40) * 1.5);
    }

    #[test]
    fn wrong_is_low_and_right_is_high() {
        assert!(loudest(&wrong().0.left) < 260.0);
        assert!(loudest(&hint().0.left) > 800.0);
        assert!(share_above(&tear(&mut Rng::new(1)).0.left, 1_500.0) > 0.7);
        assert!(loudest(&rock(1.0, &mut Rng::new(1)).0.left) < loudest(&danger(1.0).0.left));
    }

    #[test]
    fn a_new_map_ends_with_three_rising_notes() {
        let (c, _) = deal(&mut Rng::new(1));
        assert!(power(&c.left, 0.4, 0.8) > 0.0 && c.seconds() < 1.3);
        assert!(power(&c.left, 1.1, 1.2) < power(&c.left, 0.4, 0.6));
        let (back, _) = undo(&mut Rng::new(1));
        assert!(
            power(&back.left, 0.0, 0.02) < power(&back.left, 0.1, 0.2),
            "ย้อนค่อย ๆ ดัง"
        );
    }

    #[test]
    fn ping_survives_any_number() {
        for v in [0, 20, 21, u32::MAX] {
            let (c, _) = ping(v);
            assert!(c.left.iter().all(|x| x.is_finite()), "{v}");
        }
    }
}
