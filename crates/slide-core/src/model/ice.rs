//! ของอันตรายกับจุดหมาย หนามน้ำแข็ง ขอบหลุมที่แตก และเนินหิมะปักเสาธง

use super::field::{
    capsule, dot, ease, ellipsoid, join, length, meet, mix, noise, paint, rough, shade, unit,
};
use super::skin::{Shape, skin};
use super::{Mesh, V3};
use crate::rng::Rng;

/// แท่งน้ำแข็งปลายแหลมเอียงคนละทาง ปลายแดงบอกว่าเจ็บ
pub(super) fn spikes(variant: u32) -> Mesh {
    let mut rng = Rng::new(0x51CE + u64::from(variant));
    let shards: Vec<(V3, V3, f32)> = (0..9)
        .map(|i| {
            let turn = i as f32 * 2.4 + rng.unit() * 0.5;
            let out = if i == 0 {
                0.0
            } else {
                0.13 + rng.unit() * 0.19
            };
            let foot = [turn.cos() * out, -0.05, turn.sin() * out];
            let tall = 0.66 - out * 0.95 + rng.unit() * 0.10;
            let lean = out * 0.55;
            let tip = [
                foot[0] + turn.cos() * lean,
                tall,
                foot[2] + turn.sin() * lean,
            ];
            (foot, tip, 0.098 - out * 0.10)
        })
        .collect();
    let field = |p: V3| {
        let crust = ellipsoid(p, [0.0, -0.035, 0.0], [0.37, 0.060, 0.37]);
        shards.iter().fold(crust, |d, &(foot, tip, wide)| {
            // เหลี่ยมหกด้านแทนแท่งกลม แสงจะแตกเป็นหน้า ๆ
            let axis = unit([tip[0] - foot[0], tip[1] - foot[1], tip[2] - foot[2]]);
            let q = [p[0] - foot[0], p[1] - foot[1], p[2] - foot[2]];
            let up = dot(q, axis);
            let full = length([tip[0] - foot[0], tip[1] - foot[1], tip[2] - foot[2]]);
            let flat = [q[0] - axis[0] * up, q[2] - axis[2] * up];
            let six = (0..3)
                .map(|k| {
                    let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
                    (flat[0] * c + flat[1] * s).abs()
                })
                .fold(0.0, f32::max);
            let cone = (six - wide * (1.0 - up / full)) * 0.92;
            join(d, cone.max(-up - 0.05), 0.012)
        })
    };
    skin(&Shape {
        low: [-0.48, -0.13, -0.48],
        high: [0.48, 0.82, 0.48],
        step: 0.0170,
        grain: 0.0060,
        field: &field,
        color: &|p, _| {
            let deep = mix(paint(0x1F_7FB4), paint(0x6F_CBEC), ease(0.02, 0.26, p[1]));
            let glow = noise([p[0] * 24.0, p[1] * 10.0, p[2] * 24.0]);
            let c = shade(deep, 0.88 + glow * 0.2);
            let c = mix(c, paint(0xFF_1F2E), ease(0.13, 0.30, p[1]));
            mix(c, paint(0xF6_FBFF), ease(0.030, 0.000, p[1]))
        },
    })
}

/// วงน้ำแข็งแตกรอบหลุม ตรงกลางเปิดไว้ให้เห็นน้ำ
pub(super) fn rim(variant: u32) -> Mesh {
    let shift = f32::from(variant as u8) * 3.9;
    let field = move |p: V3| {
        let around = p[2].atan2(p[0]);
        let jag = noise([around.cos() * 3.1 + shift, around.sin() * 3.1, 1.0]) - 0.5;
        let from_core = length([p[0], p[2]]);
        let ring = (from_core - 0.405 - jag * 0.10).abs() - 0.055;
        let crack = (around * 3.5 + shift + jag * 2.0).sin().abs() * 0.12 - 0.012;
        let lift = 0.020 + (noise([around.cos() * 5.0, shift, around.sin() * 5.0]) - 0.4) * 0.07;
        let slab = meet(ring, (p[1] - lift * 0.5).abs() - lift.max(0.012), 0.015);
        meet(slab, -crack, 0.01)
    };
    skin(&Shape {
        low: [-0.56, -0.07, -0.56],
        high: [0.56, 0.12, 0.56],
        step: 0.0170,
        grain: 0.0060,
        field: &field,
        color: &|p, n| {
            let c = mix(paint(0x7F_C9E8), paint(0xF1_FBFF), ease(0.2, 0.9, n[1]));
            shade(
                c,
                0.9 + rough([p[0] * 12.0, p[1] * 12.0, p[2] * 12.0]) * 0.16,
            )
        },
    })
}

/// เนินหิมะเตี้ยกับเสาไม้ ผืนธงหน้าเว็บวาดเองเพราะต้องสะบัด
pub(super) fn mound() -> Mesh {
    let snow = |p: V3| {
        let lump = rough([p[0] * 6.0, p[1] * 6.0, p[2] * 6.0]) - 0.5;
        ellipsoid(p, [0.0, -0.03, 0.0], [0.42, 0.135, 0.42]) + lump * 0.035
    };
    let pole = |p: V3| {
        let stick = capsule(p, [-0.27, -0.05, -0.24], [-0.27, 1.16, -0.24], 0.023, 0.019);
        stick.min(ellipsoid(p, [-0.27, 1.19, -0.24], [0.040; 3]))
    };
    skin(&Shape {
        low: [-0.50, -0.20, -0.50],
        high: [0.50, 1.27, 0.50],
        step: 0.0210,
        grain: 0.0080,
        field: &|p| join(snow(p), pole(p), 0.03),
        color: &|p, _| {
            if pole(p) < snow(p) {
                let ring = noise([p[0] * 60.0, p[1] * 14.0, p[2] * 60.0]);
                let wood = mix(paint(0x8A_5A34), paint(0xB9_8251), ring);
                return mix(wood, paint(0xFF_C83D), ease(1.140, 1.155, p[1]));
            }
            shade(
                paint(0xFA_FDFF),
                0.93 + rough([p[0] * 9.0, 0.0, p[2] * 9.0]) * 0.1,
            )
        },
    })
}

#[cfg(test)]
mod tests {
    use super::super::gauge::{assert_uncut, bounds, islands, points, tint};
    use super::*;

    #[test]
    fn no_piece_is_cut_by_its_box() {
        for v in 0..3 {
            assert_uncut(
                "หนาม",
                &spikes(v),
                [-0.48, -0.13, -0.48],
                [0.48, 0.82, 0.48],
                0.0170,
            );
            assert_uncut(
                "ขอบหลุม",
                &rim(v),
                [-0.56, -0.07, -0.56],
                [0.56, 0.12, 0.56],
                0.0170,
            );
        }
        assert_uncut(
            "เนิน",
            &mound(),
            [-0.50, -0.20, -0.50],
            [0.50, 1.27, 0.50],
            0.0210,
        );
    }

    #[test]
    fn spikes_stand_tall_with_red_tips() {
        for v in 0..3 {
            let m = spikes(v);
            let (_, high) = bounds(&m);
            assert!((0.5..0.8).contains(&high[1]), "แบบ {v} สูง {}", high[1]);
            assert_eq!(islands(&m).len(), 1, "แบบ {v} มีเศษลอย");
            let [r, _, b] = tint(&m, |p| p[1] > 0.32);
            assert!(r > b * 3.0, "ปลายต้องแดงให้รู้ว่าเจ็บ");
            let [r, _, b] = tint(&m, |p| (0.03..0.10).contains(&p[1]));
            assert!(b > r, "โคนเป็นสีน้ำแข็ง");
        }
    }

    #[test]
    fn the_hole_stays_open_and_inside_its_cell() {
        for v in 0..3 {
            let m = rim(v);
            let nearest = points(&m.positions)
                .iter()
                .map(|p| length([p[0], p[2]]))
                .fold(f32::MAX, f32::min);
            assert!(nearest > 0.26, "แบบ {v} ขอบบังน้ำ {nearest}");
            let (low, high) = bounds(&m);
            for i in [0, 2] {
                assert!(low[i] > -0.56 && high[i] < 0.56, "แบบ {v}");
            }
            assert!(high[1] < 0.12, "ขอบเตี้ย ไม่บังเพนกวิน");
        }
    }

    #[test]
    fn the_flag_pole_stands_on_the_snow() {
        let m = mound();
        assert_eq!(islands(&m).len(), 1, "เสาต้องปักอยู่กับเนิน");
        let (_, high) = bounds(&m);
        assert!((1.18..1.26).contains(&high[1]), "หน้าเว็บวางผืนธงไว้ที่ 1.02");
        let gold = tint(&m, |p| p[1] > 1.18);
        assert!(gold[0] > gold[2] * 3.0, "ยอดเสาสีทอง {gold:?}");
        let snow = tint(&m, |p| p[1] < 0.1 && p[0] > 0.0);
        assert!(snow.iter().all(|&v| v > 0.8));
    }

    #[test]
    fn other_variants_look_different() {
        assert_ne!(spikes(0).positions, spikes(1).positions);
        assert_ne!(rim(0).positions, rim(1).positions);
        assert_eq!(spikes(2).positions, spikes(2).positions);
    }
}
