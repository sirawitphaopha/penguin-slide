//! เขียนเพลงกับเสียงประกอบเป็นไฟล์ WAV แล้วบอกตัวเลขที่ใช้ตรวจ
//!
//! `cargo run --release --example listen -- <โฟลเดอร์>`

use slide_core::sound::{Clip, Cue, RATE, cue, song, wind};
use std::path::Path;
use std::time::Instant;

fn wav(c: &Clip) -> Vec<u8> {
    let data = c.left.len() as u32 * 4;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend(b"RIFF");
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    for v in [16, 0x0002_0001, RATE, RATE * 4, 0x0010_0004] {
        out.extend(u32::to_le_bytes(v));
    }
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for (l, r) in c.left.iter().zip(&c.right) {
        for v in [l, r] {
            out.extend(((v.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
        }
    }
    out
}

fn main() -> std::io::Result<()> {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "sound".into());
    std::fs::create_dir_all(&dir)?;
    let mut all = vec![("song".to_owned(), Instant::now(), song())];
    all.push(("wind".into(), Instant::now(), wind()));
    for k in Cue::ALL {
        all.push((format!("{k:?}").to_lowercase(), Instant::now(), cue(k, 0)));
    }
    for (name, _, c) in &all {
        let top = c
            .left
            .iter()
            .chain(&c.right)
            .fold(0.0_f32, |m, v| m.max(v.abs()));
        let mean = (c.left.iter().map(|v| v * v).sum::<f32>() / c.left.len() as f32).sqrt();
        println!(
            "{name:<8} ยาว {:>5.2} วินาที ยอด {top:.2} เฉลี่ย {mean:.3}",
            c.seconds()
        );
        std::fs::write(Path::new(&dir).join(format!("{name}.wav")), wav(c))?;
    }
    Ok(())
}
