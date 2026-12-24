//! หิมะที่หนักเบาเองและลมที่เปลี่ยนทิศ ไม่ผูกกับรหัสแมพ

use crate::rng::Rng;

/// อากาศตอนหนึ่ง
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weather {
    /// หิมะตกแค่ไหน 0 ไม่ตก ถึง 1 ตกหนัก
    pub snow: f32,
    /// ลมไปทางขวา หน่วยช่องต่อวินาที
    pub wind_x: f32,
    /// ลมเข้าหาคนดู หน่วยช่องต่อวินาที
    pub wind_z: f32,
}

/// อากาศที่วินาที `time` นับจากเริ่ม · ค่าไหลต่อเนื่องไม่กระโดด
#[must_use]
pub fn at(seed: u32, time: f32) -> Weather {
    let time = if time.is_finite() { time.max(0.0) } else { 0.0 };
    let slow = drift(seed, 1, time / 26.0);
    let gust = drift(seed, 2, time / 7.0);
    let heavy = (slow * 1.30 - 0.03).clamp(0.0, 1.0);
    let turn = drift(seed, 3, time / 19.0) * std::f32::consts::TAU;
    let speed = 0.25 + heavy * 1.5 * (0.4 + 0.6 * gust);
    Weather {
        snow: heavy,
        wind_x: turn.cos() * speed,
        wind_z: turn.sin() * speed * 0.6,
    }
}

/// ค่าสุ่ม 0 ถึง 1 ที่ไหลจากจุดเวลาหนึ่งไปอีกจุดแบบนุ่ม
fn drift(seed: u32, lane: u64, time: f32) -> f32 {
    let knot = time.floor();
    let value = |k: u64| Rng::new((u64::from(seed) << 24) ^ (lane << 60) ^ k).unit();
    let part = time - knot;
    let ease = part * part * (3.0 - 2.0 * part);
    let (a, b) = (value(knot as u64), value(knot as u64 + 1));
    a + (b - a) * ease
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_smoothly_and_reaches_both_calm_and_heavy() {
        let (mut calm, mut heavy) = (false, false);
        for seed in 0..20 {
            let mut last = at(seed, 0.0);
            for step in 1..3_000 {
                let now = at(seed, step as f32 * 0.1);
                assert!((0.0..=1.0).contains(&now.snow));
                assert!((now.snow - last.snow).abs() < 0.03);
                assert!((now.wind_x - last.wind_x).abs() < 0.3);
                calm |= now.snow < 0.05;
                heavy |= now.snow > 0.9;
                last = now;
            }
        }
        assert!(calm && heavy);
    }

    #[test]
    fn a_broken_clock_is_harmless() {
        assert_eq!(at(1, f32::NAN), at(1, 0.0));
        assert_eq!(at(1, -5.0), at(1, 0.0));
    }

    #[test]
    fn the_same_moment_has_the_same_weather() {
        assert_eq!(at(7, 123.4), at(7, 123.4));
        assert_ne!(at(7, 123.4), at(8, 123.4));
    }

    #[test]
    fn the_wind_grows_with_the_snow_but_never_wild() {
        for step in 0..20_000 {
            let w = at(3, step as f32 * 0.25);
            let speed = w.wind_x.hypot(w.wind_z / 0.6);
            assert!((0.24..=1.76).contains(&speed), "ลม {speed}");
            assert!(speed <= 0.26 + w.snow * 1.5);
        }
    }

    #[test]
    fn a_page_left_open_for_a_month_still_has_weather() {
        let w = at(5, 60.0 * 60.0 * 24.0 * 30.0);
        assert!(w.snow.is_finite() && w.wind_x.is_finite() && w.wind_z.is_finite());
        assert_eq!(at(1, f32::INFINITY), at(1, 0.0));
    }
}
