//! หุ้มผิวให้สนามระยะด้วยวิธี surface nets
//!
//! แบ่งที่ว่างเป็นลูกบาศก์เล็ก ลูกไหนผิวตัดผ่าน วางจุดหนึ่งจุดกลางรอยตัด
//! แล้วต่อจุดของลูกบาศก์ที่อยู่ติดกันเป็นแผ่น ผิวที่ได้เรียบและปิดสนิท

use super::field::{dot, sub, unit};
use super::{Mesh, V3};

/// ของที่จะหุ้ม
pub(super) struct Shape<'a> {
    /// มุมต่ำสุดของกล่องที่ครอบ ต้องกว้างกว่าของจริงเล็กน้อย
    pub low: V3,
    /// มุมสูงสุด
    pub high: V3,
    /// ขนาดลูกบาศก์ เล็กลงคือละเอียดขึ้น
    pub step: f32,
    /// ความละเอียดของทิศตั้งฉาก เล็กกว่า `step` ได้ แสงเงาจะละเอียดกว่าตาข่าย
    pub grain: f32,
    /// ระยะถึงผิว ข้างในติดลบ
    pub field: &'a dyn Fn(V3) -> f32,
    /// สีของจุดบนผิว รับตำแหน่งกับทิศตั้งฉาก
    pub color: &'a dyn Fn(V3, V3) -> V3,
}

const NONE: u32 = u32::MAX;

/// มุมทั้งแปดของลูกบาศก์ บิต 0 คือ x บิต 1 คือ y บิต 2 คือ z
const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (2, 3),
    (4, 5),
    (6, 7),
    (0, 2),
    (1, 3),
    (4, 6),
    (5, 7),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

struct Grid {
    size: [usize; 3],
    values: Vec<f32>,
}

impl Grid {
    fn at(&self, x: usize, y: usize, z: usize) -> usize {
        x + self.size[0] * (y + self.size[1] * z)
    }
}

pub(super) fn skin(shape: &Shape<'_>) -> Mesh {
    let grid = measure(shape);
    let mut mesh = Mesh::default();
    let mut dots = vec![NONE; grid.values.len()];
    let [nx, ny, nz] = grid.size;
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                if let Some(at) = crossing(shape, &grid, [x, y, z]) {
                    dots[grid.at(x, y, z)] = mesh.points() as u32;
                    let at = settle(shape, at);
                    let normal = slope(shape, at);
                    mesh.push(at, normal, (shape.color)(at, normal));
                }
            }
        }
    }
    stitch(&grid, &dots, &mut mesh);
    mesh
}

fn measure(shape: &Shape<'_>) -> Grid {
    let span = sub(shape.high, shape.low);
    let size = span.map(|s| (s / shape.step).ceil() as usize + 1);
    let mut values = Vec::with_capacity(size[0] * size[1] * size[2]);
    for z in 0..size[2] {
        for y in 0..size[1] {
            for x in 0..size[0] {
                let deep = (shape.field)(corner(shape, [x, y, z]));
                // ผนังกล่องนับเป็นข้างนอกเสมอ รูปทรงที่ล้นกล่องจึงถูกปิดฝา ไม่เหลือรู
                let wall = [x, y, z]
                    .iter()
                    .zip(size)
                    .any(|(&i, n)| i == 0 || i + 1 == n);
                values.push(if wall {
                    deep.max(shape.step * 0.5)
                } else {
                    deep
                });
            }
        }
    }
    Grid { size, values }
}

fn corner(shape: &Shape<'_>, [x, y, z]: [usize; 3]) -> V3 {
    [
        shape.low[0] + x as f32 * shape.step,
        shape.low[1] + y as f32 * shape.step,
        shape.low[2] + z as f32 * shape.step,
    ]
}

/// จุดกลางของรอยตัดในลูกบาศก์ลูกหนึ่ง
fn crossing(shape: &Shape<'_>, grid: &Grid, [x, y, z]: [usize; 3]) -> Option<V3> {
    let value = |c: usize| grid.values[grid.at(x + (c & 1), y + (c >> 1 & 1), z + (c >> 2))];
    let inside = (0..8).filter(|&c| value(c) < 0.0).count();
    if inside == 0 || inside == 8 {
        return None;
    }
    let mut sum = [0.0; 3];
    let mut hits = 0.0;
    for (a, b) in EDGES {
        let (va, vb) = (value(a), value(b));
        if (va < 0.0) == (vb < 0.0) {
            continue;
        }
        let part = va / (va - vb);
        for (axis, total) in sum.iter_mut().enumerate() {
            let (from, to) = ((a >> axis & 1) as f32, (b >> axis & 1) as f32);
            *total += from + (to - from) * part;
        }
        hits += 1.0;
    }
    let base = corner(shape, [x, y, z]);
    Some([
        base[0] + sum[0] / hits * shape.step,
        base[1] + sum[1] / hits * shape.step,
        base[2] + sum[2] / hits * shape.step,
    ])
}

/// ทิศตั้งฉากกับผิว
fn slope(shape: &Shape<'_>, p: V3) -> V3 {
    let h = shape.grain;
    let f = shape.field;
    unit([
        f([p[0] + h, p[1], p[2]]) - f([p[0] - h, p[1], p[2]]),
        f([p[0], p[1] + h, p[2]]) - f([p[0], p[1] - h, p[2]]),
        f([p[0], p[1], p[2] + h]) - f([p[0], p[1], p[2] - h]),
    ])
}

/// ขยับจุดเข้าหาผิวจริงอีกนิด ขอบบางจะได้ไม่หยัก
fn settle(shape: &Shape<'_>, p: V3) -> V3 {
    let n = slope(shape, p);
    let off = (shape.field)(p).clamp(-shape.step * 0.5, shape.step * 0.5);
    [p[0] - n[0] * off, p[1] - n[1] * off, p[2] - n[2] * off]
}

/// ต่อจุดเป็นแผ่น ขอบเส้นไหนข้างหนึ่งในข้างหนึ่งนอก มีแผ่นหนึ่งแผ่นล้อมมัน
fn stitch(grid: &Grid, dots: &[u32], mesh: &mut Mesh) {
    let [nx, ny, nz] = grid.size;
    let stride = [1, nx, nx * ny];
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let here = grid.at(x, y, z);
                let spot = [x, y, z];
                let solid = grid.values[here] < 0.0;
                for axis in 0..3 {
                    // เส้นที่วิ่งไปตามผนังกล่องมีลูกบาศก์ล้อมไม่ครบสี่ลูก และไม่มีผิวตัดผ่าน
                    if spot[(axis + 1) % 3] == 0 || spot[(axis + 2) % 3] == 0 {
                        continue;
                    }
                    if solid == (grid.values[here + stride[axis]] < 0.0) {
                        continue;
                    }
                    let (u, v) = (stride[(axis + 1) % 3], stride[(axis + 2) % 3]);
                    let ring = [
                        dots[here - u - v],
                        dots[here - v],
                        dots[here],
                        dots[here - u],
                    ];
                    if ring.contains(&NONE) {
                        continue;
                    }
                    let [a, b, c, d] = ring;
                    if solid {
                        mesh.indices.extend([a, b, c, a, c, d]);
                    } else {
                        mesh.indices.extend([a, c, b, a, d, c]);
                    }
                }
            }
        }
    }
    debug_assert!(faces_out(mesh), "แผ่นหันผิดด้าน");
}

/// แผ่นส่วนใหญ่หันออกทิศเดียวกับทิศตั้งฉากของจุด
fn faces_out(mesh: &Mesh) -> bool {
    let point = |list: &[f32], i: u32| {
        let at = i as usize * 3;
        [list[at], list[at + 1], list[at + 2]]
    };
    let mut good = 0;
    for t in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| point(&mesh.positions, i));
        let (e, f) = (sub(b, a), sub(c, a));
        let cross = [
            e[1] * f[2] - e[2] * f[1],
            e[2] * f[0] - e[0] * f[2],
            e[0] * f[1] - e[1] * f[0],
        ];
        if dot(cross, point(&mesh.normals, t[0])) >= 0.0 {
            good += 1;
        }
    }
    good * 3 * 10 >= mesh.indices.len() * 9
}

#[cfg(test)]
mod tests {
    use super::super::field::{ellipsoid, length};
    use super::super::gauge::{bounds, islands, outward, points, volume};
    use super::*;

    fn wrap(half: f32, step: f32, field: &dyn Fn(V3) -> f32) -> Mesh {
        skin(&Shape {
            low: [-half; 3],
            high: [half; 3],
            step,
            grain: step * 0.5,
            field,
            color: &|p, n| [p[0].abs(), n[1].abs(), 0.5],
        })
    }

    fn ball(p: V3) -> f32 {
        length(p) - 0.5
    }

    #[test]
    fn a_ball_comes_out_round_and_the_right_size() {
        let m = wrap(0.8, 0.05, &ball);
        for (p, n) in points(&m.positions).iter().zip(points(&m.normals)) {
            assert!((length(*p) - 0.5).abs() < 0.004, "จุดหลุดผิวไป {}", length(*p));
            assert!((length(*n) - 1.0).abs() < 1e-3);
            assert!(dot(*n, *p) > 0.49, "ทิศตั้งฉากต้องชี้ออก");
        }
        let real = 4.0 / 3.0 * std::f32::consts::PI * 0.125;
        assert!((volume(&m) / real - 1.0).abs() < 0.02, "{}", volume(&m));
        assert!(outward(&m) > 0.999);
        assert_eq!(islands(&m).len(), 1);
    }

    #[test]
    fn finer_steps_give_more_points_not_a_bigger_shape() {
        let (rough, fine) = (wrap(0.8, 0.1, &ball), wrap(0.8, 0.05, &ball));
        assert!(fine.points() > rough.points() * 3);
        assert!((volume(&fine) / volume(&rough) - 1.0).abs() < 0.05);
    }

    #[test]
    fn a_shape_bigger_than_its_box_is_closed_with_a_lid() {
        // ทรงล้นกล่องทุกด้าน เดิมผิวหายไปทั้งด้านจนมองทะลุ
        let m = wrap(0.3, 0.05, &|p| length(p) - 0.4);
        let sides: std::collections::HashSet<(u32, u32)> = m
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)])
            .collect();
        assert!(!sides.is_empty());
        assert!(sides.iter().all(|&(a, b)| sides.contains(&(b, a))));
        assert!(volume(&m) > 0.0);
    }

    #[test]
    fn nothing_and_everything_have_no_holes_to_draw() {
        assert_eq!(wrap(0.5, 0.1, &|_| 1.0).points(), 0);
        let solid = wrap(0.5, 0.1, &|_| -1.0);
        assert!(volume(&solid) > 0.5, "เต็มกล่องได้ก้อนสี่เหลี่ยม");
    }

    #[test]
    fn two_shapes_stay_two_shapes() {
        let m = wrap(1.0, 0.05, &|p| {
            ellipsoid([p[0].abs(), p[1], p[2]], [0.5, 0.0, 0.0], [0.2; 3])
        });
        let parts = islands(&m);
        assert_eq!(parts.len(), 2);
        assert!(parts[0].abs_diff(parts[1]) * 20 < parts[0], "{parts:?}");
        let (low, high) = bounds(&m);
        assert!((low[0] + high[0]).abs() < 0.01);
    }

    #[test]
    fn colour_is_asked_at_the_final_spot() {
        let m = wrap(0.8, 0.1, &ball);
        for (i, c) in points(&m.colors).iter().enumerate() {
            assert!((c[0] - points(&m.positions)[i][0].abs()).abs() < 1e-6);
            assert!((c[1] - points(&m.normals)[i][1].abs()).abs() < 1e-6);
        }
    }
}
