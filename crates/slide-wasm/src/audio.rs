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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_has_two_ears_of_the_same_length() {
        for kind in 0..24 {
            let s = cue(kind, 0).unwrap();
            assert_eq!(s.left().len(), s.right().len());
            assert!(!s.left().is_empty());
        }
        assert!(cue(24, 0).is_none());
        assert_eq!(cue(0, 0).unwrap().rate(), 32_000);
    }

    #[test]
    fn the_long_loops_are_the_right_ones() {
        // สลับเพลงกับลมแล้วหน้าเว็บจะดังผิดที่
        let long = |s: &Sound| s.left().len() as u32 / s.rate();
        assert_eq!((long(&song()), long(&wind())), (77, 12));
    }
}
