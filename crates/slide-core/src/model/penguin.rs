//! เพนกวินกษัตริย์ หลังเทาน้ำเงิน อกขาวไล่เหลือง แก้มส้ม หัวโตกว่าของจริงนิดให้ดูการ์ตูน

use super::field::{
    capsule, ease, ellipsoid, join, length, mix, noise, paint, rough, shade, turn_x,
};
use super::skin::{Shape, skin};
use super::{Mesh, V3};

fn trunk(p: V3) -> f32 {
    let hips = ellipsoid(p, [0.0, 0.30, 0.0], [0.235, 0.29, 0.215]);
    let chest = ellipsoid(p, [0.0, 0.48, 0.02], [0.195, 0.23, 0.175]);
    let head = ellipsoid(p, [0.0, 0.80, 0.02], [0.158, 0.15, 0.158]);
    let tail = ellipsoid(turn_x(sub_tail(p), 0.5), [0.0; 3], [0.075, 0.028, 0.12]);
    join(join(join(hips, chest, 0.12), head, 0.10), tail, 0.06)
}

fn sub_tail(p: V3) -> V3 {
    [p[0], p[1] - 0.075, p[2] + 0.21]
}

fn beak(p: V3) -> f32 {
    let top = capsule(p, [0.0, 0.782, 0.15], [0.0, 0.757, 0.292], 0.036, 0.011);
    let low = capsule(p, [0.0, 0.758, 0.14], [0.0, 0.742, 0.262], 0.027, 0.009);
    join(top, low, 0.008)
}

pub(super) fn body() -> Mesh {
    skin(&Shape {
        low: [-0.30, -0.03, -0.38],
        high: [0.30, 1.0, 0.34],
        step: 0.0105,
        grain: 0.0053,
        field: &|p| join(trunk(p), beak(p), 0.018),
        color: &body_color,
    })
}

fn body_color(p: V3, _: V3) -> V3 {
    let [x, y, z] = p;
    let side = x.abs();
    if beak(p) < trunk(p) - 0.004 {
        let lip = ease(0.010, 0.0, (y - (0.772 - (z - 0.15) * 0.17)).abs());
        let tip = ease(0.24, 0.30, z);
        let c = mix(paint(0xF5_8A1F), paint(0xB8_4A12), tip);
        return shade(c, 1.0 - lip * 0.55);
    }

    // หลังกับหัว มีลายขนละเอียดตามแนวยาว
    let down = noise([x * 46.0, y * 15.0, z * 46.0]) - 0.5;
    let back = mix(paint(0x3A_4F6B), paint(0x22_3044), ease(0.15, 0.62, y));
    let mut c = mix(back, paint(0x12_1822), ease(0.60, 0.70, y));
    c = shade(c, 1.0 + down * 0.5);

    // หน้าอกกับท้อง ขอบหยักนิดเหมือนขนจริง
    let ragged = (rough([x * 22.0, y * 22.0, z * 22.0]) - 0.5) * 0.10;
    let oval = (x / 0.205).powi(2) + ((y - 0.30) / 0.375).powi(2) + ragged;
    let belly = ease(1.03, 0.90, oval) * ease(-0.01, 0.05, z);
    let gold = ease(0.44, 0.66, y);
    let front = mix(paint(0xFD_FAF3), paint(0xFF_C94A), gold * 0.85);
    c = mix(c, shade(front, 1.0 + down * 0.10), belly);

    // แก้มส้มสองข้าง ลากลงมาหาอก
    let cheek = length([
        (side - 0.142) / 0.055,
        (y - 0.755 + (z - 0.02) * 0.3) / 0.075,
        (z - 0.005) / 0.055,
    ]) + ragged;
    c = mix(c, paint(0xFF_9A1F), ease(1.08, 0.86, cheek));

    // หน้าขาวรอบตา ให้ตาดำเห็นชัดบนหัวดำ
    let mask = length([(side - 0.064) / 0.070, (y - 0.822) / 0.080]) + ragged * 0.35;
    let face = ease(1.06, 0.95, mask) * ease(0.05, 0.09, z);
    c = mix(c, paint(0xFC_FBF6), face);
    // เลือดฝาดใต้ตา
    let blush = length([(side - 0.098) / 0.026, (y - 0.775) / 0.018]);
    mix(c, paint(0xFF_A79A), ease(1.3, 0.3, blush) * face * 0.75)
}

pub(super) fn eyes() -> Mesh {
    let ball = |p: V3| {
        ellipsoid(
            [p[0].abs(), p[1], p[2]],
            [0.062, 0.826, 0.148],
            [0.027, 0.033, 0.020],
        )
    };
    skin(&Shape {
        low: [-0.11, 0.77, 0.11],
        high: [0.11, 0.88, 0.19],
        step: 0.0050,
        grain: 0.0025,
        field: &ball,
        color: &|p, _| {
            // ประกายตาสองจุด ตาจะดูมีชีวิตแม้แสงไม่สะท้อนพอดี
            let big = length([p[0].abs() - 0.054, p[1] - 0.838]);
            let small = length([p[0].abs() - 0.070, p[1] - 0.815]);
            let spark = ease(0.0095, 0.0070, big).max(ease(0.0050, 0.0030, small));
            mix(paint(0x0B_0E14), paint(0xFF_FFFF), spark)
        },
    })
}

pub(super) fn wing() -> Mesh {
    // จุดหมุนอยู่หัวไหล่ที่ศูนย์ ปลายครีบชี้ลง
    let field = |p: V3| {
        let bend = 0.9 * p[1] * p[1];
        let q = [p[0] - bend, p[1], p[2] + p[1] * 0.12];
        let blade = ellipsoid(q, [0.0, -0.150, 0.0], [0.030, 0.200, 0.078]);
        let arm = ellipsoid(q, [-0.008, -0.030, 0.0], [0.036, 0.070, 0.062]);
        join(blade, arm, 0.04)
    };
    skin(&Shape {
        low: [-0.07, -0.38, -0.12],
        high: [0.18, 0.07, 0.15],
        step: 0.0085,
        grain: 0.0043,
        field: &field,
        color: &|p, n| {
            let down = noise([p[0] * 50.0, p[1] * 18.0, p[2] * 50.0]) - 0.5;
            let out = mix(paint(0x3A_4F6B), paint(0x1B_2636), ease(-0.05, -0.32, p[1]));
            let c = mix(paint(0xF4_F3EE), out, ease(-0.35, -0.05, n[0]));
            shade(c, 1.0 + down * 0.4)
        },
    })
}

pub(super) fn foot() -> Mesh {
    let field = |p: V3| {
        let web = ellipsoid(p, [0.0, -0.012, 0.055], [0.082, 0.017, 0.090]);
        let toe =
            |x: f32, z: f32| capsule(p, [x * 0.3, 0.004, -0.02], [x, -0.010, z], 0.030, 0.019);
        let toes = toe(-0.062, 0.125)
            .min(toe(0.0, 0.150))
            .min(toe(0.062, 0.125));
        join(web, toes, 0.022)
    };
    skin(&Shape {
        low: [-0.12, -0.06, -0.09],
        high: [0.12, 0.07, 0.20],
        step: 0.0075,
        grain: 0.0037,
        field: &field,
        color: &|p, _| {
            let claw = ease(0.142, 0.156, p[2] + p[0].abs() * 0.42);
            let wrinkle = noise([p[0] * 40.0, 0.0, p[2] * 90.0]) * 0.25;
            let c = mix(paint(0xF2_8A25), paint(0xD9_6512), wrinkle * 2.0);
            mix(c, paint(0x2A_2320), claw)
        },
    })
}

pub(super) fn scarf() -> Mesh {
    let field = |p: V3| {
        let knit = (p[0].atan2(p[2]) * 34.0).sin() * 0.0022;
        let ring = length([p[0], (p[2] - 0.018) * 1.06]) - 0.136;
        let loop_ = length([ring, (p[1] - 0.655) * 0.92]) - 0.043;
        let knot = ellipsoid(p, [0.075, 0.635, 0.155], [0.042, 0.046, 0.034]);
        let end = capsule(p, [0.082, 0.62, 0.170], [0.104, 0.46, 0.212], 0.030, 0.038);
        let flat = end.max((p[2] - 0.185 - (0.62 - p[1]) * 0.20).abs() - 0.020);
        join(join(loop_, knot, 0.02), flat, 0.02) + knit
    };
    skin(&Shape {
        low: [-0.21, 0.40, -0.20],
        high: [0.21, 0.73, 0.28],
        step: 0.0080,
        grain: 0.0040,
        field: &field,
        color: &|p, _| {
            let red = paint(0xE0_3127);
            let cream = paint(0xFF_F1DC);
            let stripe = if p[2] > 0.165 && p[1] < 0.60 {
                ((p[1] - 0.44) * 30.0).rem_euclid(1.6)
            } else {
                ((p[0].atan2(p[2]) + 0.4) * 1.75).rem_euclid(1.6)
            };
            let wool = noise([p[0] * 90.0, p[1] * 90.0, p[2] * 90.0]) * 0.22;
            let c = mix(
                red,
                cream,
                ease(1.05, 1.12, stripe) * ease(1.50, 1.44, stripe),
            );
            shade(c, 0.88 + wool)
        },
    })
}

#[cfg(test)]
mod tests {
    use super::super::gauge::{assert_uncut, bounds, islands, points, tint};
    use super::*;

    #[test]
    fn no_piece_is_cut_by_its_box() {
        assert_uncut(
            "ลำตัว",
            &body(),
            [-0.30, -0.03, -0.38],
            [0.30, 1.0, 0.34],
            0.0105,
        );
        assert_uncut(
            "ตา",
            &eyes(),
            [-0.11, 0.77, 0.11],
            [0.11, 0.88, 0.19],
            0.0050,
        );
        assert_uncut(
            "ครีบ",
            &wing(),
            [-0.07, -0.38, -0.12],
            [0.18, 0.07, 0.15],
            0.0085,
        );
        assert_uncut(
            "เท้า",
            &foot(),
            [-0.12, -0.06, -0.09],
            [0.12, 0.07, 0.20],
            0.0075,
        );
        assert_uncut(
            "ผ้าพันคอ",
            &scarf(),
            [-0.21, 0.40, -0.20],
            [0.21, 0.73, 0.28],
            0.0080,
        );
    }

    #[test]
    fn every_piece_is_one_lump_and_the_eyes_are_two() {
        for (name, m) in [
            ("ลำตัว", body()),
            ("ครีบ", wing()),
            ("เท้า", foot()),
            ("ผ้าพันคอ", scarf()),
        ] {
            assert_eq!(islands(&m).len(), 1, "{name} มีเศษลอย");
        }
        assert_eq!(islands(&eyes()).len(), 2);
    }

    #[test]
    fn it_is_shaped_and_coloured_like_a_penguin() {
        let m = body();
        let (low, high) = bounds(&m);
        assert!(
            (0.85..1.0).contains(&high[1]) && low[1] > -0.02,
            "สูง {low:?} {high:?}"
        );
        assert!((low[0] + high[0]).abs() < 0.01, "ซ้ายขวาต้องเท่ากัน");
        assert!(high[2] > 0.28, "ปากต้องยื่นไปข้างหน้า");
        let back = tint(&m, |p| p[2] < -0.12 && p[1] > 0.4);
        assert!(back.iter().all(|&v| v < 0.12), "หลังต้องเข้ม {back:?}");
        let belly = tint(&m, |p| {
            p[2] > 0.17 && (0.2..0.35).contains(&p[1]) && p[0].abs() < 0.06
        });
        assert!(belly.iter().all(|&v| v > 0.75), "ท้องต้องขาว {belly:?}");
        let [r, g, b] = tint(&m, |p| p[2] > 0.22 && p[1] > 0.7);
        assert!(r > g * 1.5 && g > b, "ปากต้องส้ม {r} {g} {b}");
        let [r, g, _] = tint(&scarf(), |_| true);
        assert!(r > g * 1.5, "ผ้าพันคอแดงสลับครีม");
    }

    #[test]
    fn the_eyes_sit_on_the_face_and_shine() {
        let (low, high) = bounds(&eyes());
        assert!((low[0] + high[0]).abs() < 0.002);
        let m = eyes();
        // ตาต้องโผล่พ้นผิวหน้า ไม่จมอยู่ในหัว
        let shown = points(&m.positions)
            .iter()
            .filter(|p| trunk(**p) > 0.0)
            .count();
        assert!(shown * 4 > m.points(), "เห็นตาแค่ {shown} จาก {}", m.points());
        let white = points(&m.colors).iter().filter(|c| c[0] > 0.8).count();
        assert!(white > 4, "ต้องมีประกายตา");
    }
}
