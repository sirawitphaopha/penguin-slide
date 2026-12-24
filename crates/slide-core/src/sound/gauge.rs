//! หูของข้อทดสอบ แยกเสียงเป็นความถี่แล้วบอกว่าดังตรงไหน

use super::RATE;
use std::f32::consts::TAU;

const WINDOW: usize = 4_096;

/// พลังงานแต่ละช่องความถี่ เฉลี่ยทั้งเสียง ช่องละ `RATE / WINDOW` Hz
fn spectrum(sound: &[f32]) -> Vec<f32> {
    let mut total = vec![0.0; WINDOW / 2];
    for start in (0..sound.len()).step_by(WINDOW / 2) {
        let mut re: Vec<f32> = (0..WINDOW)
            .map(|i| {
                let fade = 0.5 - 0.5 * (TAU * i as f32 / WINDOW as f32).cos();
                sound.get(start + i).copied().unwrap_or(0.0) * fade
            })
            .collect();
        let mut im = vec![0.0; WINDOW];
        fourier(&mut re, &mut im);
        for (i, t) in total.iter_mut().enumerate() {
            *t += re[i] * re[i] + im[i] * im[i];
        }
    }
    total
}

fn fourier(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        for block in (0..n).step_by(half * 2) {
            for k in 0..half {
                let (s, c) = (-TAU * k as f32 / (half * 2) as f32).sin_cos();
                let (a, b) = (block + k, block + k + half);
                let (x, y) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        half *= 2;
    }
}

fn hz_of(bin: usize) -> f32 {
    bin as f32 * RATE as f32 / WINDOW as f32
}

/// ความถี่ที่ดังที่สุด
pub(super) fn loudest(sound: &[f32]) -> f32 {
    let all = spectrum(sound);
    let top = (2..all.len()).max_by(|&a, &b| all[a].total_cmp(&all[b]));
    top.map_or(0.0, hz_of)
}

/// สัดส่วนพลังงานที่อยู่เหนือความถี่นี้ 0 ถึง 1
pub(super) fn share_above(sound: &[f32], hz: f32) -> f32 {
    let all = spectrum(sound);
    let high: f32 = (0..all.len())
        .filter(|&i| hz_of(i) > hz)
        .map(|i| all[i])
        .sum();
    high / all.iter().sum::<f32>()
}

pub(super) fn peak(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |m, v| m.max(v.abs()))
}

/// ความดังเฉลี่ยของช่วงเวลาหนึ่ง หน่วยวินาที
pub(super) fn power(sound: &[f32], from: f32, to: f32) -> f32 {
    let at = |s: f32| ((s * RATE as f32) as usize).min(sound.len());
    let part = &sound[at(from)..at(to)];
    (part.iter().map(|v| v * v).sum::<f32>() / part.len().max(1) as f32).sqrt()
}

#[test]
fn the_ear_itself_hears_right() {
    let note: Vec<f32> = (0..RATE as usize)
        .map(|i| (TAU * 1_000.0 * i as f32 / RATE as f32).sin())
        .collect();
    assert!((loudest(&note) - 1_000.0).abs() < 8.0);
    assert!(share_above(&note, 900.0) > 0.99 && share_above(&note, 1_100.0) < 0.01);
    assert!((power(&note, 0.0, 1.0) - 0.707).abs() < 0.001);
}
