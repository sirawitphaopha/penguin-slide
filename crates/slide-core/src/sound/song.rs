//! เพลงประจำเกม แต่งใหม่สำหรับเกมนี้ กล่องดนตรีกับฮาร์ป คีย์ D ช้า ๆ
//!
//! 24 ห้อง ท่อนแรก 8 ท่อนกลาง 8 กลับท่อนแรก 8 แล้ววนต่อกันได้ไม่มีรอยต่อ

use super::room::room;
use super::tone::{bass, brush, chime, harp, pad};
use super::{Clip, noise};
use crate::rng::Rng;

const BEAT: f32 = 60.0 / 74.0;
const BAR: f32 = BEAT * 4.0;

/// คอร์ดต่อห้อง ตัวแรกคือเบส ที่เหลือคือเสียงประสานจากต่ำไปสูง
const CHORDS: [[i32; 5]; 16] = [
    [38, 57, 62, 64, 66], // D add9
    [37, 57, 61, 64, 69], // A/C#
    [35, 54, 59, 62, 69], // Bm7
    [31, 55, 59, 62, 66], // Gmaj7
    [42, 57, 62, 66, 69], // D/F#
    [40, 55, 59, 62, 67], // Em7
    [31, 55, 59, 62, 66], // Gmaj7
    [33, 57, 62, 64, 69], // Asus4
    [35, 54, 59, 62, 69], // Bm7
    [30, 54, 57, 61, 64], // F#m7
    [31, 55, 59, 62, 66], // Gmaj7
    [38, 57, 62, 66, 69], // D
    [40, 55, 59, 62, 67], // Em7
    [35, 54, 59, 62, 66], // Bm
    [31, 55, 59, 62, 66], // Gmaj7
    [33, 55, 57, 61, 64], // A7
];
/// ห้องที่ 23 กับ 24 ลงจบกลับบ้าน
const HOME: [[i32; 5]; 2] = [[33, 55, 57, 61, 64], [38, 57, 62, 66, 69]];

/// ทำนอง ต่อห้อง คู่ละ (จังหวะที่เริ่ม, โน้ต)
const TUNE: [&[(f32, i32)]; 16] = [
    &[(0.0, 78), (1.0, 81), (1.5, 78), (2.5, 76)],
    &[(0.0, 76), (1.0, 73), (2.0, 69)],
    &[(0.0, 74), (1.0, 78), (1.5, 76), (2.5, 74)],
    &[(0.0, 71), (2.0, 74), (3.0, 76)],
    &[(0.0, 78), (1.0, 81), (1.5, 83), (2.5, 81)],
    &[(0.0, 79), (1.0, 76), (2.0, 74)],
    &[(0.0, 74), (1.0, 71), (2.0, 74), (3.0, 78)],
    &[(0.0, 76), (2.5, 74)],
    &[(0.0, 78), (0.5, 81), (1.0, 85), (2.5, 83)],
    &[(0.0, 81), (1.5, 78), (2.5, 76)],
    &[(0.0, 74), (0.5, 78), (1.0, 81), (2.5, 79)],
    &[(0.0, 78), (2.0, 74)],
    &[(0.0, 76), (0.5, 79), (1.0, 83), (2.5, 81)],
    &[(0.0, 78), (1.5, 76), (2.5, 74)],
    &[(0.0, 71), (1.0, 74), (2.0, 78), (3.0, 81)],
    &[(0.0, 79), (1.0, 76), (2.0, 73)],
];
const TUNE_HOME: [&[(f32, i32)]; 2] = [&[(0.0, 76), (1.0, 74), (2.0, 73), (3.0, 76)], &[(0.0, 74)]];

/// ห้องที่เท่าไหร่ใช้คอร์ดกับทำนองไหน
fn bar(n: usize) -> (&'static [i32; 5], &'static [(f32, i32)]) {
    let blank: (&[i32; 5], &[(f32, i32)]) = (&CHORDS[0], &[]);
    let pair = match n {
        22 | 23 => HOME.get(n - 22).zip(TUNE_HOME.get(n - 22)),
        _ => CHORDS.get(n % 16).zip(TUNE.get(n % 16)),
    };
    pair.map_or(blank, |(c, t)| (c, *t))
}

/// เพลงทั้งเพลง ราว 78 วินาที
#[must_use]
pub fn song() -> Clip {
    let mut clip = Clip::silent(BAR * 24.0);
    let mut rng = Rng::new(0x534E_4F57);
    for n in 0..24 {
        let (chord, tune) = bar(n);
        let start = n as f32 * BAR;
        let middle = (8..16).contains(&n);
        let [root, notes @ ..] = *chord;

        for (i, &note) in notes.iter().enumerate() {
            let voice = pad(note as f32, BAR + 1.3);
            clip.lay(&voice, start, 0.055, i as f32 * 0.4 - 0.6);
        }
        clip.lay(&bass(root as f32, 2.4), start, 0.26, 0.0);
        clip.lay(&bass(root as f32 + 7.0, 1.5), start + BEAT * 2.5, 0.10, 0.0);

        // ฮาร์ปเดินขึ้นแล้ววนลง ท่อนกลางถี่ขึ้น
        let steps: &[(f32, usize)] = if middle {
            &[
                (0.5, 0),
                (1.0, 1),
                (1.5, 2),
                (2.0, 3),
                (2.5, 2),
                (3.0, 1),
                (3.5, 2),
            ]
        } else {
            &[(0.5, 0), (1.0, 1), (2.0, 2), (3.0, 3), (3.5, 1)]
        };
        for &(beat, pick) in steps {
            let Some(&note) = notes.get(pick) else {
                continue;
            };
            let late = noise(&mut rng) * 0.010;
            let soft = 0.085 + rng.unit() * 0.03;
            let pan = pick as f32 * 0.22 - 0.5;
            clip.lay(
                &harp(note as f32 + 12.0, 1.8),
                start + beat * BEAT + late.abs(),
                soft,
                pan,
            );
        }
        for &(beat, note) in tune {
            let late = rng.unit() * 0.014;
            let loud = 0.185 + rng.unit() * 0.045;
            clip.lay(
                &chime(note as f32, 3.2),
                start + beat * BEAT + late,
                loud,
                0.22,
            );
        }
        // เกล็ดประกายตอบทำนองห้องเว้นห้อง
        if n % 2 == 1 {
            let top = notes.last().copied().unwrap_or(66) as f32 + 24.0;
            clip.lay(&chime(top, 2.2), start + BEAT * 3.5, 0.045, -0.7);
            clip.lay(&chime(top + 5.0, 2.2), start + BEAT * 3.75, 0.035, 0.75);
        }
        if middle {
            for beat in [1.0, 3.0] {
                let hush = brush(0.30, 5_200.0, &mut rng);
                clip.lay(&hush, start + beat * BEAT, 0.075, 0.35);
            }
        }
    }
    room(&mut clip, 0.55, 0.86, true);
    clip.level(0.72);
    clip
}
