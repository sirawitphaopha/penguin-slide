//! ต้นสนรอบกระดาน กิ่งเป็นชั้น หิมะเกาะด้านบน

use super::field::{capsule, ease, join, length, mix, noise, paint, rough, shade};
use super::skin::{Shape, skin};
use super::{Mesh, V3};

/// ครึ่งความกว้างของกล่องที่ปั้น ต้องกว้างกว่าปลายกิ่ง ไม่งั้นปลายกิ่งโดนตัดแบน
const REACH: f32 = 1.26;
const STEP: f32 = 0.07;

pub(super) fn pine(variant: u32) -> Mesh {
    let shift = f32::from(variant as u8) * 11.3;
    let field = move |p: V3| {
        let around = p[0].atan2(p[2]);
        let from_core = length([p[0], p[2]]);
        let mut d = capsule(p, [0.0, -0.1, 0.0], [0.0, 1.0, 0.0], 0.10, 0.05);
        for layer in 0..5 {
            let k = f32::from(layer as u8);
            let foot = 0.42 + k * 0.44;
            let wide = 0.82 - k * 0.145;
            let tall = 0.86 - k * 0.06;
            let fringe = 1.0 + 0.15 * (around * 8.0 + k * 2.3 + shift).sin();
            let up = p[1] - foot;
            // กรวยที่ชายกิ่งตกลงเล็กน้อย
            let cone = (from_core / fringe - wide * (1.0 - up / tall)) * 0.68;
            let floor = -(up + from_core * 0.16);
            d = join(d, cone.max(floor * 0.9), 0.025);
        }
        d + (rough([p[0] * 3.0 + shift, p[1] * 3.0, p[2] * 3.0]) - 0.5) * 0.045
    };
    skin(&Shape {
        low: [-REACH, -0.2, -REACH],
        high: [REACH, 3.2, REACH],
        step: STEP,
        grain: 0.0300,
        field: &field,
        color: &|p, n| {
            let leaf = noise([p[0] * 9.0, p[1] * 9.0, p[2] * 9.0]);
            let green = mix(paint(0x17_463F), paint(0x2F_6E5C), leaf);
            let c = shade(green, 0.6 + 0.4 * ease(0.3, 2.6, p[1]));
            mix(
                c,
                paint(0xF6_FBFF),
                ease(0.40, 0.62, n[1] + (leaf - 0.5) * 0.15) * 0.9,
            )
        },
    })
}

#[cfg(test)]
mod tests {
    use super::super::gauge::{bounds, islands, points};
    use super::*;

    #[test]
    fn branches_end_before_the_box_does() {
        for variant in 0..6 {
            for p in pine(variant).positions.as_chunks::<3>().0 {
                let far = p[0].abs().max(p[2].abs());
                assert!(far < REACH - STEP * 1.5, "แบบ {variant} กิ่งยาวถึง {far}");
            }
        }
    }

    #[test]
    fn it_is_one_green_tree_with_snow_facing_up() {
        for variant in 0..3 {
            let m = pine(variant);
            assert_eq!(islands(&m)[0], m.points(), "แบบ {variant} มีเศษลอย");
            let (low, high) = bounds(&m);
            assert!(
                high[1] > 2.5 && high[1] < 3.2 - STEP,
                "แบบ {variant} สูง {}",
                high[1]
            );
            assert!(low[1] < 0.0, "โคนต้องจมหิมะ ไม่ลอย");
            let (mut up, mut side) = (Vec::new(), Vec::new());
            for (n, c) in points(&m.normals).iter().zip(points(&m.colors)) {
                if n[1] > 0.7 {
                    up.push(c[0]);
                } else if n[1] < 0.2 {
                    side.push(c[0]);
                }
            }
            let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
            assert!(mean(&up) > mean(&side) * 3.0, "หิมะเกาะด้านบน");
        }
    }
}
