//! รูปทรงพื้นฐานกับตัวกลืนรูปทรง

use super::V3;

pub(super) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn length<const N: usize>(a: [f32; N]) -> f32 {
    a.iter().map(|v| v * v).sum::<f32>().sqrt()
}

pub(super) fn unit(a: V3) -> V3 {
    let l = length(a).max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// ทรงรี
pub(super) fn ellipsoid(p: V3, center: V3, radius: V3) -> f32 {
    let q = sub(p, center);
    let near = length([q[0] / radius[0], q[1] / radius[1], q[2] / radius[2]]);
    let far = length([
        q[0] / (radius[0] * radius[0]),
        q[1] / (radius[1] * radius[1]),
        q[2] / (radius[2] * radius[2]),
    ]);
    if far < 1e-6 {
        return -radius[0].min(radius[1]).min(radius[2]);
    }
    near * (near - 1.0) / far
}

/// แท่งปลายมนที่สองปลายหนาไม่เท่ากัน
pub(super) fn capsule(p: V3, a: V3, b: V3, ra: f32, rb: f32) -> f32 {
    let (pa, ba) = (sub(p, a), sub(b, a));
    let along = (dot(pa, ba) / dot(ba, ba).max(1e-9)).clamp(0.0, 1.0);
    let q = [
        pa[0] - ba[0] * along,
        pa[1] - ba[1] * along,
        pa[2] - ba[2] * along,
    ];
    length(q) - (ra + (rb - ra) * along)
}

/// รวมสองทรงแบบกลืนรอยต่อกว้าง `k`
pub(super) fn join(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// เอาเฉพาะส่วนที่ทับกัน แบบลบเหลี่ยมกว้าง `k`
pub(super) fn meet(a: f32, b: f32, k: f32) -> f32 {
    -join(-a, -b, k)
}

/// หมุนรอบแกน x
pub(super) fn turn_x(p: V3, angle: f32) -> V3 {
    let (s, c) = angle.sin_cos();
    [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c]
}

/// หมุนรอบแกน y
pub(super) fn turn_y(p: V3, angle: f32) -> V3 {
    let (s, c) = angle.sin_cos();
    [p[0] * c + p[2] * s, p[1], p[2] * c - p[0] * s]
}

/// ไล่จาก 0 ถึง 1 แบบนุ่มระหว่าง `from` กับ `to`
pub(super) fn ease(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// ผสมสองสี
pub(super) fn mix(a: V3, b: V3, t: f32) -> V3 {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// ทำสีให้สว่างหรือมืดลง
pub(super) fn shade(c: V3, by: f32) -> V3 {
    c.map(|v| (v * by).clamp(0.0, 1.0))
}

/// สีจากเลขฐานสิบหกแบบที่ใช้บนเว็บ แปลงเป็นเชิงเส้น
pub(super) fn paint(hex: u32) -> V3 {
    [hex >> 16, hex >> 8, hex].map(|v| {
        let s = (v & 255) as f32 / 255.0;
        if s <= 0.040_45 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    })
}

fn grain(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ (z as u32).wrapping_mul(0xCB1A_B31F);
    h = (h ^ (h >> 13)).wrapping_mul(0x5BD1_E995);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// ความขรุขระต่อเนื่อง 0 ถึง 1
pub(super) fn noise(p: V3) -> f32 {
    let base = p.map(f32::floor);
    let [x, y, z] = base.map(|v| v as i32);
    let [u, v, w] = sub(p, base).map(|t| t * t * (3.0 - 2.0 * t));
    let line = |dy: i32, dz: i32| {
        let a = grain(x, y + dy, z + dz);
        a + (grain(x + 1, y + dy, z + dz) - a) * u
    };
    let face = |dz: i32| {
        let a = line(0, dz);
        a + (line(1, dz) - a) * v
    };
    let a = face(0);
    a + (face(1) - a) * w
}

/// ความขรุขระซ้อนสามชั้น หยาบไปละเอียด
pub(super) fn rough(p: V3) -> f32 {
    noise(p) * 0.55 + noise(p.map(|v| v * 2.1 + 7.3)) * 0.3 + noise(p.map(|v| v * 4.3 + 2.9)) * 0.15
}
