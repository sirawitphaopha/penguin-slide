//! หินถูกตัดเป็นเหลี่ยม ผิวขรุขระ มีหิมะกองบนยอด

use super::field::{dot, ease, ellipsoid, join, meet, mix, paint, rough, shade, unit};
use super::skin::{Shape, skin};
use super::{Mesh, V3};
use crate::rng::Rng;

pub(super) fn rock(variant: u32) -> Mesh {
    let mut rng = Rng::new(0x60C4 + u64::from(variant));
    let mut spin = || rng.unit() * 2.0 - 1.0;
    // หน้าตัดสิบเอ็ดหน้าหันออกรอบตัว
    let cuts: Vec<(V3, f32)> = (0..11)
        .map(|_| {
            let n = unit([spin(), spin() * 0.75 + 0.12, spin()]);
            (n, 0.325 + spin() * 0.055)
        })
        .collect();
    let wide = [
        0.43 + spin() * 0.015,
        0.40 + spin() * 0.05,
        0.43 + spin() * 0.015,
    ];
    let shift = f32::from(variant as u8) * 5.7;

    let stone = move |p: V3| {
        let q = [p[0], p[1] - 0.25, p[2]];
        let mut d = ellipsoid(q, [0.0; 3], wide);
        for (n, far) in &cuts {
            d = meet(d, dot(q, *n) - far, 0.035);
        }
        let grit = rough([p[0] * 7.0 + shift, p[1] * 7.0, p[2] * 7.0]) - 0.5;
        d + grit * 0.040
    };
    let snow = |p: V3| {
        let lump = rough([p[0] * 4.0 + shift, 3.0, p[2] * 4.0]);
        let line = 0.405 + (lump - 0.5) * 0.42;
        let puff = stone([p[0], p[1] - 0.048, p[2]]) - 0.008;
        meet(puff, line - p[1], 0.07)
    };
    skin(&Shape {
        low: [-0.50, -0.12, -0.50],
        high: [0.50, 0.80, 0.50],
        step: 0.0300,
        grain: 0.0080,
        field: &|p| join(stone(p), snow(p), 0.02),
        color: &|p, n| {
            let grain = rough([p[0] * 16.0 + shift, p[1] * 26.0, p[2] * 16.0]);
            let warm = rough([p[0] * 3.0, p[1] * 3.0 + shift, p[2] * 3.0]);
            let mut c = mix(paint(0x3F_4D60), paint(0x76_8494), grain);
            c = mix(c, paint(0x7D_6A59), ease(0.55, 0.75, warm) * 0.5);
            c = shade(c, 0.55 + 0.45 * ease(-0.02, 0.22, p[1]));
            // เกล็ดน้ำแข็งเกาะตามซอกที่หงายขึ้น
            let dust = ease(0.45, 0.85, n[1] + (grain - 0.5) * 0.9);
            c = mix(c, paint(0xDF_ECF6), dust * 0.30);
            let white = shade(paint(0xF8_FCFF), 0.94 + grain * 0.08);
            mix(c, white, ease(0.006, -0.006, snow(p) - stone(p)))
        },
    })
}
