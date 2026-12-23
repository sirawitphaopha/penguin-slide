//! ปลาส้มตัวอ้วน มีเกล็ด เหงือก และครีบมีก้าน

use super::field::{
    capsule, ease, ellipsoid, join, length, mix, noise, paint, shade, turn_x, turn_y,
};
use super::skin::{Shape, skin};
use super::{Mesh, V3};

fn flesh(p: V3) -> f32 {
    let trunk = ellipsoid(p, [0.0, 0.0, 0.03], [0.108, 0.150, 0.270]);
    let stalk = capsule(p, [0.0, 0.005, -0.12], [0.0, 0.01, -0.33], 0.085, 0.034);
    let lips = ellipsoid(p, [0.0, -0.012, 0.286], [0.034, 0.030, 0.030]);
    join(join(trunk, stalk, 0.09), lips, 0.035)
}

fn fins(p: V3) -> f32 {
    let blade = |center: V3, tilt: f32, radius: V3| {
        let q = [p[0] - center[0], p[1] - center[1], p[2] - center[2]];
        ellipsoid(turn_x(q, tilt), [0.0; 3], radius)
    };
    let tail = join(
        blade([0.0, 0.105, -0.435], -0.72, [0.015, 0.150, 0.062]),
        blade([0.0, -0.085, -0.435], 0.72, [0.015, 0.140, 0.058]),
        0.05,
    );
    let sail = blade([0.0, 0.142, -0.005], 0.28, [0.013, 0.095, 0.140]);
    let keel = blade([0.0, -0.135, -0.110], -0.5, [0.012, 0.070, 0.062]);
    let q = turn_y([p[0].abs() - 0.118, p[1] + 0.045, p[2] - 0.055], 0.62);
    let hand = ellipsoid(turn_x(q, 0.5), [0.0; 3], [0.012, 0.045, 0.095]);
    tail.min(sail).min(keel).min(hand)
}

pub(super) fn body() -> Mesh {
    skin(&Shape {
        low: [-0.24, -0.27, -0.58],
        high: [0.24, 0.29, 0.36],
        step: 0.0092,
        grain: 0.0046,
        field: &|p| join(flesh(p), fins(p), 0.022),
        color: &color,
    })
}

fn color(p: V3, _: V3) -> V3 {
    let [x, y, z] = p;
    if fins(p) < flesh(p) - 0.002 {
        // ก้านครีบเป็นเส้นแผ่ออกจากโคน
        let spread = (y - 0.01).atan2(z + 0.25) * 26.0;
        let ray = spread.sin() * 0.5 + 0.5;
        return mix(paint(0xFF_B347), paint(0xE8_5A18), ray * 0.65);
    }
    let top = mix(paint(0xFF_8A24), paint(0xD8_3A10), ease(0.02, 0.13, y));
    let mut c = mix(paint(0xFF_EBC8), top, ease(-0.12, 0.0, y));
    // เกล็ดเรียงสลับแถวเหมือนกระเบื้อง
    let row = ((y + 0.5) / 0.026).floor();
    let along = (z / 0.034 + row * 0.5).rem_euclid(1.0) - 0.5;
    let up = ((y + 0.5) / 0.026).rem_euclid(1.0) - 0.5;
    let edge = ease(0.36, 0.52, length([along, up]));
    let scaled = ease(0.13, 0.09, z) * ease(-0.33, -0.26, z);
    c = shade(c, 1.0 + (0.12 - edge * 0.42) * scaled);
    // เหงือกเป็นเส้นโค้ง
    let gill = (length([(z - 0.235) / 0.105, y / 0.125]) - 1.0).abs();
    let behind = ease(0.215, 0.185, z);
    c = shade(c, 1.0 - ease(0.10, 0.0, gill) * behind * 0.55);
    // ปาก
    let mouth = ease(0.007, 0.002, (y + 0.014).abs()) * ease(0.285, 0.300, z);
    c = shade(c, 1.0 - mouth * 0.8);
    shade(c, 0.93 + noise([x * 30.0, y * 30.0, z * 30.0]) * 0.14)
}

pub(super) fn eyes() -> Mesh {
    skin(&Shape {
        low: [-0.12, 0.0, 0.14],
        high: [0.12, 0.09, 0.24],
        step: 0.0055,
        grain: 0.0027,
        field: &|p| {
            let q = [p[0].abs(), p[1], p[2]];
            ellipsoid(q, [0.070, 0.045, 0.190], [0.024, 0.034, 0.034])
        },
        color: &|p, _| {
            let r = length([p[1] - 0.046, p[2] - 0.194]);
            let white = mix(paint(0x0A_0C10), paint(0xFF_F6DC), ease(0.018, 0.021, r));
            let spark = ease(0.0070, 0.0045, length([p[1] - 0.056, p[2] - 0.203]));
            mix(white, paint(0xFF_FFFF), spark)
        },
    })
}
