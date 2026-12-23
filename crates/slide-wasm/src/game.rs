//! เกมหนึ่งรอบที่หน้าเว็บถืออยู่

use slide_core::board::Dir;
use slide_core::level::Candidate;
use slide_core::play::{Play, Press};
use wasm_bindgen::prelude::*;

/// การเล่นหนึ่งรอบ
#[wasm_bindgen]
pub struct Game(Play);

#[wasm_bindgen]
impl Game {
    /// เริ่มเกมจากตัวเลขที่ `makeLevel` ให้มา
    ///
    /// # Errors
    /// ตัวเลขเสียหรือไม่ใช่ด่านที่เล่นได้
    #[wasm_bindgen(constructor)]
    pub fn new(level: &[u32]) -> Result<Self, JsError> {
        Candidate::unpack(level)
            .map(|c| Self(Play::new(c)))
            .ok_or_else(|| JsError::new("broken level"))
    }

    /// กดทิศ 0 ขึ้น 1 ขวา 2 ลง 3 ซ้าย · คืน 0 ติดอยู่ 1 ไถลได้ 2 จบไปแล้ว
    pub fn press(&mut self, dir: u8) -> u8 {
        match Dir::from_index(dir).map(|d| self.0.press(d)) {
            Some(Press::Slid(_)) => 1,
            Some(Press::Over) => 2,
            Some(Press::Blocked) | None => 0,
        }
    }

    /// ย้อนหนึ่งครั้ง
    pub fn undo(&mut self) -> bool {
        self.0.undo()
    }

    /// เริ่มด่านเดิมใหม่
    pub fn restart(&mut self) {
        self.0.restart();
    }

    /// ใบ้ ได้เลขทิศ · ไม่มีทางไปได้ `undefined`
    pub fn hint(&mut self) -> Option<u8> {
        self.0.hint().map(Dir::index)
    }

    /// ถ้ากดทิศนี้จะไปหยุดช่องไหน ใช้วาดลูกศรใบ้
    #[must_use]
    pub fn peek(&self, dir: u8) -> u32 {
        let now = self.0.now();
        Dir::from_index(dir).map_or(now.end, |d| {
            self.0.level().board.slide(now.end, d, now.hearts).end
        }) as u32
    }

    /// ช่องต่อด้าน
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn side(&self) -> u32 {
        self.0.level().board.side() as u32
    }

    /// ของในทุกช่อง 0 น้ำแข็ง 1 หิน 2 หนาม 3 หลุม
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn tiles(&self) -> Vec<u8> {
        self.0.level().board.bytes()
    }

    /// ช่องเริ่ม
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn start(&self) -> u32 {
        self.0.level().board.start as u32
    }

    /// ช่องของปลา
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn goal(&self) -> u32 {
        self.0.level().board.goal as u32
    }

    /// เฉลยสั้นที่สุดกี่ครั้ง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn best(&self) -> u32 {
        self.0.level().best()
    }

    /// ช่องตามทางสั้นที่สุด
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn path(&self) -> Vec<u32> {
        let path = &self.0.level().path;
        path.iter().map(|&(cell, _)| cell as u32).collect()
    }

    /// เพนกวินอยู่ช่องไหน
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn at(&self) -> u32 {
        self.0.now().end as u32
    }

    /// หัวใจที่เหลือ
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn hearts(&self) -> u32 {
        self.0.now().hearts
    }

    /// 0 กำลังเล่น 1 ถึงปลา 2 ตกน้ำ 3 หัวใจหมด
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn status(&self) -> u8 {
        let now = self.0.now();
        if now.sunk {
            2
        } else if now.hearts == 0 {
            3
        } else {
            u8::from(self.0.won())
        }
    }

    /// กดไปแล้วกี่ครั้ง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn presses(&self) -> u32 {
        self.0.presses()
    }

    /// ขอใบ้ไปกี่ครั้ง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn hints(&self) -> u32 {
        self.0.hints()
    }

    /// ต้องกดอีกกี่ครั้ง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn left(&self) -> Option<u32> {
        self.0.left()
    }

    /// คะแนนเต็ม 100
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn score(&self) -> u32 {
        self.0.score()
    }

    /// ย้อนได้ไหม
    #[wasm_bindgen(getter, js_name = canUndo)]
    #[must_use]
    pub fn can_undo(&self) -> bool {
        self.0.can_undo()
    }
}
