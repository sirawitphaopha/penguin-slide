//! เสียงที่ส่งให้หน้าเว็บเล่น

use slide_core::sound::{self, Clip, Cue, RATE};
use wasm_bindgen::prelude::*;

/// เสียงหนึ่งท่อน
#[wasm_bindgen]
pub struct Sound(Clip);

#[wasm_bindgen]
impl Sound {
    /// หูซ้าย
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn left(&self) -> Vec<f32> {
        self.0.left.clone()
    }

    /// หูขวา
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn right(&self) -> Vec<f32> {
        self.0.right.clone()
    }

    /// ตัวอย่างต่อวินาที
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn rate(&self) -> u32 {
        RATE
    }
}

/// เสียงประกอบตามเลขของ [`Cue::ALL`]
#[wasm_bindgen]
#[must_use]
pub fn cue(kind: u8, variant: u32) -> Option<Sound> {
    Cue::from_index(kind).map(|k| Sound(sound::cue(k, variant)))
}

/// เพลงประจำเกม วนต่อกันได้
#[wasm_bindgen]
#[must_use]
pub fn song() -> Sound {
    Sound(sound::song())
}

/// เสียงลม วนต่อกันได้
#[wasm_bindgen]
#[must_use]
pub fn wind() -> Sound {
    Sound(sound::wind())
}
