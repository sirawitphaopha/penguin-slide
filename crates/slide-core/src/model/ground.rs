//! ทุ่งหิมะรอบกระดาน ขอบเป็นคันหิมะ ไกลออกไปเป็นเนิน

use super::Mesh;
use super::field::{ease, mix, paint, rough, shade, unit};

/// เส้นแบ่งต่อด้านนอกหนึ่งข้าง
const RINGS: usize = 46;
/// ไกลจากขอบกระดานออกไปกี่ช่อง
const REACH: f32 = 46.0;

fn height(x: f32, z: f32, half: f32) -> f32 {
    let out = x.abs().max(z.abs()) - half;
    if out <= 0.0 {
        return -0.02;
    }
    let bank = 0.24 * ease(0.0, 0.42, out);
    let lump = (rough([x * 0.9, 1.7, z * 0.9]) - 0.42) * 0.50 * ease(0.15, 1.6, out);
    let hill = rough([x * 0.075 + 4.0, 9.1, z * 0.075]) * 9.0 * ease(7.0, 34.0, out);
    bank + lump + hill
}

/// ทุ่งหิมะที่เว้นช่องตรงกลางไว้ให้กระดานด้านละ `side` ช่อง
#[must_use]
pub fn ground(side: usize) -> Mesh {
    let half = side as f32 * 0.5;
    // ใกล้กระดานถี่ ไกลออกไปห่าง
    let mut line: Vec<f32> = (0..=RINGS)
        .rev()
        .map(|i| -half - REACH * (i as f32 / RINGS as f32).powf(2.1))
        .collect();
    let inner = side * 2;
    line.extend((1..inner).map(|i| -half + i as f32 * 0.5));
    line.extend((0..=RINGS).map(|i| half + REACH * (i as f32 / RINGS as f32).powf(2.1)));

    let mut mesh = Mesh::default();
    for &z in &line {
        for &x in &line {
            let h = 0.05;
            let y = height(x, z, half);
            let n = unit([
                height(x - h, z, half) - height(x + h, z, half),
                2.0 * h,
                height(x, z - h, half) - height(x, z + h, half),
            ]);
            let hollow = rough([x * 0.9, 1.7, z * 0.9]);
            let c = mix(paint(0xA9_CBE4), paint(0xF4_FAFF), ease(0.24, 0.62, hollow));
            mesh.push([x, y, z], n, shade(c, 0.98));
        }
    }
    let count = line.len();
    let hole = RINGS..RINGS + inner;
    for row in 0..count - 1 {
        for col in 0..count - 1 {
            if hole.contains(&row) && hole.contains(&col) {
                continue;
            }
            let a = (row * count + col) as u32;
            let below = a + count as u32;
            mesh.indices
                .extend([a, below, a + 1, a + 1, below, below + 1]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::super::gauge::{bounds, outward, points};
    use super::*;

    #[test]
    fn leaves_a_hole_exactly_as_big_as_the_board() {
        for side in [7, 13] {
            let m = ground(side);
            let half = side as f32 * 0.5;
            for t in m.indices.as_chunks::<3>().0 {
                let mid = |axis: usize| {
                    t.iter()
                        .map(|&i| m.positions[i as usize * 3 + axis])
                        .sum::<f32>()
                        / 3.0
                };
                assert!(mid(0).abs() > half || mid(2).abs() > half);
            }
        }
    }

    #[test]
    fn it_reaches_the_horizon_and_faces_up() {
        for side in [3, 7, 9, 11, 13, 32] {
            let m = ground(side);
            let far = side as f32 * 0.5 + REACH;
            let (low, high) = bounds(&m);
            assert!((high[0] - far).abs() < 0.01 && (low[2] + far).abs() < 0.01);
            assert!(low[1] > -0.5 && high[1] < 10.0, "{side} {low:?} {high:?}");
            assert!(points(&m.normals).iter().all(|n| n[1] > 0.0));
            assert!(outward(&m) > 0.999, "มองจากข้างบนต้องเห็น");
            assert!(m.positions.iter().chain(&m.colors).all(|v| v.is_finite()));
            let most = m.points() as u32;
            assert!(m.indices.iter().all(|&i| i < most));
        }
    }

    #[test]
    fn the_snow_does_not_bury_the_edge_of_the_board() {
        for side in [7_u8, 9, 11, 13] {
            let half = f32::from(side) * 0.5;
            for step in 0..200 {
                let along = (step as f32 / 100.0 - 1.0) * half;
                assert!(height(along, half + 0.01, half) < 0.02, "ขอบกระดานต้องโล่ง");
                assert!(height(along, half - 0.2, half) < 0.0);
            }
        }
    }
}
