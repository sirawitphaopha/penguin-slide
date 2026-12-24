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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::make_level;

    fn open(code: &str) -> Game {
        Game(Play::new(
            Candidate::unpack(&make_level(code).unwrap()).unwrap(),
        ))
    }

    #[test]
    fn a_whole_game_reports_every_number_the_page_shows() {
        let mut g = open("01TP-2R0C");
        assert_eq!((g.side(), g.start(), g.goal()), (7, 42, 1));
        assert_eq!((g.at(), g.hearts(), g.status()), (42, 3, 0));
        assert_eq!(g.tiles().len(), 49);
        assert_eq!((g.best(), g.left()), (5, Some(5)));
        let way = g.path();
        assert_eq!((way.len(), way[0], way[5]), (6, 42, 1));
        for (i, dir) in [1, 0, 3, 0, 1].into_iter().enumerate() {
            assert_eq!(g.peek(dir), way[i + 1], "ลูกศรใบ้ต้องชี้ช่องที่จะไปหยุดจริง");
            assert_eq!(g.press(dir), 1);
            assert_eq!(g.at(), way[i + 1]);
        }
        assert_eq!((g.status(), g.score(), g.presses()), (1, 100, 5));
        assert_eq!(g.press(0), 2, "จบแล้วกดไม่ได้");
        assert!(!g.undo() && !g.can_undo());
        g.restart();
        assert_eq!((g.at(), g.presses(), g.status()), (42, 0, 0));
    }

    #[test]
    fn a_blocked_or_unknown_direction_costs_nothing() {
        let mut g = open("01TP-2R0C");
        assert_eq!(g.press(2), 0, "ติดขอบล่าง");
        for nonsense in [4, 99, 255] {
            assert_eq!(g.press(nonsense), 0);
            assert_eq!(g.peek(nonsense), 42);
        }
        assert_eq!(g.presses(), 0);
    }

    #[test]
    fn water_and_no_hearts_are_different_endings() {
        let mut g = open("01TP-2R0C");
        g.press(0);
        assert_eq!((g.status(), g.left(), g.hint()), (2, None, None));
        assert!(g.can_undo() && g.undo());
        assert_eq!((g.status(), g.hearts()), (0, 3));
        let mut g = open("0000-0012");
        for dir in [3, 0, 1, 3, 1] {
            g.press(dir);
        }
        assert_eq!((g.status(), g.hearts()), (3, 0));
    }

    #[test]
    fn hints_are_counted_and_point_the_short_way() {
        let mut g = open("01TP-2R0C");
        assert_eq!((g.hint(), g.hint(), g.hints()), (Some(1), Some(1), 1));
    }
}
