//! ตัวเชื่อมสมองเกมกับหน้าเว็บ
//!
//! ไม่มีกติกาเกมในไฟล์นี้ แค่แปลงชนิดข้อมูลให้ข้ามไปฝั่งเบราว์เซอร์ได้
//! งานหนัก ([`make_level`] [`Trace`] [`sculpt`] [`survey`] [`song`]) หน้าเว็บเรียกจากเธรดแยก

mod audio;
mod game;
mod lab;
mod shape;

pub use audio::{Sound, cue, song, wind};
pub use game::Game;
pub use lab::{BoardView, Trace, survey};
pub use shape::{Shape, ground, sculpt};

use slide_core::code::{CodeError, MapCode, SEED_BITS};
use slide_core::level::{Density, Level, make};
use slide_core::place::Method;
use wasm_bindgen::prelude::*;

/// เขียนรหัสแมพ · `method` เป็น 0 คือให้เมล็ดเลือก นอกนั้นเลขวิธีบวกหนึ่ง
#[wasm_bindgen(js_name = writeCode)]
#[must_use]
pub fn write_code(level: u8, method: u8, density: u8, seed: u32) -> String {
    MapCode {
        level: Level::from_index(level).unwrap_or(Level::Easy),
        method: method.checked_sub(1).and_then(Method::from_index),
        density: Density::from_index(density).unwrap_or(Density::Any),
        seed: seed & ((1 << SEED_BITS) - 1),
    }
    .text()
}

/// อ่านรหัสที่คนพิมพ์ · ถูกได้ `[ระดับ, วิธี, ความหนาแน่น, เมล็ด]`
///
/// # Errors
/// โยนเหตุผล `length` `letter` `mistyped` หรือ `unknown` ให้หน้าเว็บเลือกข้อความเอง
#[wasm_bindgen(js_name = readCode)]
pub fn read_code(text: &str) -> Result<Vec<u32>, JsError> {
    let code = MapCode::read(text).map_err(|e| {
        JsError::new(match e {
            CodeError::Length => "length",
            CodeError::Letter => "letter",
            CodeError::Mistyped => "mistyped",
            CodeError::Unknown => "unknown",
        })
    })?;
    Ok(vec![
        u32::from(code.level.index()),
        code.method.map_or(0, |m| u32::from(m.index()) + 1),
        u32::from(code.density.index()),
        code.seed,
    ])
}

/// ทำด่านจากรหัส ได้ตัวเลขไว้ส่งให้ [`Game`] · รหัสที่ทำด่านไม่ได้คืน `undefined`
#[wasm_bindgen(js_name = makeLevel)]
#[must_use]
pub fn make_level(code: &str) -> Option<Vec<u32>> {
    make(MapCode::read(code).ok()?).map(|m| m.chosen.pack())
}

/// อากาศที่วินาทีนั้น ได้ `[หิมะ, ลมทางขวา, ลมเข้าหาคนดู]`
#[wasm_bindgen]
#[must_use]
pub fn weather(seed: u32, time: f32) -> Vec<f32> {
    let w = slide_core::weather::at(seed, time);
    vec![w.snow, w.wind_x, w.wind_z]
}
