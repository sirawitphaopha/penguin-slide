//! ไม้บรรทัดวัดตาข่าย ใช้ในข้อทดสอบเท่านั้น

use super::field::{dot, sub};
use super::{Mesh, V3};

pub(super) fn points(list: &[f32]) -> &[V3] {
    list.as_chunks::<3>().0
}

/// มุมต่ำสุดกับมุมสูงสุดของตาข่าย
pub(super) fn bounds(m: &Mesh) -> (V3, V3) {
    points(&m.positions)
        .iter()
        .fold(([f32::MAX; 3], [f32::MIN; 3]), |(low, high), p| {
            (
                std::array::from_fn(|i| low[i].min(p[i])),
                std::array::from_fn(|i| high[i].max(p[i])),
            )
        })
}

pub(super) fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn triangles(m: &Mesh) -> impl Iterator<Item = [V3; 3]> + '_ {
    let at = points(&m.positions);
    let list = m.indices.as_chunks::<3>().0;
    list.iter().map(move |t| t.map(|i| at[i as usize]))
}

/// ปริมาตร ติดลบแปลว่าผิวกลับด้าน
pub(super) fn volume(m: &Mesh) -> f32 {
    triangles(m)
        .map(|[a, b, c]| dot(a, cross(b, c)) / 6.0)
        .sum()
}

/// สัดส่วนแผ่นที่หันออกตรงกับทิศตั้งฉากที่ใช้ทำแสงเงา
pub(super) fn outward(m: &Mesh) -> f32 {
    let normals = points(&m.normals);
    let good = triangles(m)
        .zip(m.indices.as_chunks::<3>().0)
        .filter(|([a, b, c], t)| {
            dot(cross(sub(*b, *a), sub(*c, *a)), normals[t[0] as usize]) >= 0.0
        })
        .count();
    good as f32 / (m.indices.len() / 3) as f32
}

/// จำนวนก้อนที่ไม่ติดกัน พร้อมจำนวนจุดของแต่ละก้อน ใหญ่ก่อน
pub(super) fn islands(m: &Mesh) -> Vec<usize> {
    let mut boss: Vec<usize> = (0..m.points()).collect();
    fn root(boss: &mut [usize], mut i: usize) -> usize {
        while boss[i] != i {
            boss[i] = boss[boss[i]];
            i = boss[i];
        }
        i
    }
    for t in m.indices.as_chunks::<3>().0 {
        let first = root(&mut boss, t[0] as usize);
        for &i in &t[1..] {
            let other = root(&mut boss, i as usize);
            boss[other] = first;
        }
    }
    let mut size = vec![0; boss.len()];
    for i in 0..boss.len() {
        size[root(&mut boss, i)] += 1;
    }
    size.retain(|&n| n > 0);
    size.sort_unstable_by(|a, b| b.cmp(a));
    size
}

/// สีเฉลี่ยของจุดที่เข้าเงื่อนไข
pub(super) fn tint(m: &Mesh, pick: impl Fn(V3) -> bool) -> V3 {
    let mut sum = [0.0; 3];
    let mut n = 0.0;
    for (p, c) in points(&m.positions).iter().zip(points(&m.colors)) {
        if pick(*p) {
            sum = std::array::from_fn(|i| sum[i] + c[i]);
            n += 1.0;
        }
    }
    assert!(n > 0.0, "ไม่มีจุดในบริเวณที่ถาม");
    sum.map(|v| v / n)
}

/// ผิวทุกจุดห่างจากผนังกล่องที่ใช้ปั้น ชิดผนังแปลว่าโดนตัดแบน
/// ก้นของที่วางบนพื้นถูกตัดใต้พื้นได้ ไม่มีใครเห็น
pub(super) fn assert_uncut(name: &str, m: &Mesh, low: V3, high: V3, step: f32) {
    let (a, b) = bounds(m);
    for i in 0..3 {
        let buried = i == 1 && a[i] < -0.05;
        assert!(
            buried || a[i] > low[i] + step * 1.2,
            "{name} แกน {i} ชนผนังล่าง {} จาก {}",
            a[i],
            low[i]
        );
        assert!(
            b[i] < high[i] - step * 1.2,
            "{name} แกน {i} ชนผนังบน {} จาก {}",
            b[i],
            high[i]
        );
    }
}
