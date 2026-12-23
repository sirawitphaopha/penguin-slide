//! ข้อมูลของหน้าเบื้องหลังเกม ว่ารหัสหนึ่งรหัสกลายเป็นด่านได้ยังไง

use slide_core::board::Board;
use slide_core::code::MapCode;
use slide_core::level::{Candidate, Level, Made, make};
use slide_core::place::Method;
use wasm_bindgen::prelude::*;

/// กระดานหนึ่งแผ่นพร้อมผลตรวจ
#[wasm_bindgen]
#[derive(Clone)]
pub struct BoardView {
    tiles: Vec<u8>,
    /// ช่องเริ่ม
    pub start: u32,
    /// ช่องของปลา
    pub goal: u32,
    /// เหตุผลที่ถูกคัดทิ้ง · 255 คือผ่าน
    pub reject: u8,
    /// เฉลยกี่ครั้ง
    pub best: u32,
    /// ความลวง
    pub decoys: u32,
    /// จำนวนจุดหยุด
    pub stops: u32,
    /// คะแนนความน่าเล่น
    pub charm: u32,
}

#[wasm_bindgen]
impl BoardView {
    /// ของในทุกช่อง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn tiles(&self) -> Vec<u8> {
        self.tiles.clone()
    }
}

impl BoardView {
    fn bare(board: &Board, reject: u8) -> Self {
        Self {
            tiles: board.bytes(),
            start: board.start as u32,
            goal: board.goal as u32,
            reject,
            best: 0,
            decoys: 0,
            stops: 0,
            charm: 0,
        }
    }

    fn passed(c: &Candidate) -> Self {
        Self {
            best: c.best(),
            decoys: c.decoys,
            stops: c.report.stops.len() as u32,
            charm: c.charm(),
            ..Self::bare(&c.board, 255)
        }
    }
}

/// ทุกขั้นที่เกิดขึ้นตอนทำด่านจากรหัส
#[wasm_bindgen]
pub struct Trace(Made);

#[wasm_bindgen]
impl Trace {
    /// ทำด่านจากรหัสแล้วเก็บทุกขั้นไว้
    ///
    /// # Errors
    /// อ่านรหัสไม่ได้ (`code`) หรือรหัสนี้ทำด่านไม่ได้ (`none`)
    #[wasm_bindgen(constructor)]
    pub fn new(code: &str) -> Result<Self, JsError> {
        let code = MapCode::read(code).map_err(|_| JsError::new("code"))?;
        make(code).map(Self).ok_or_else(|| JsError::new("none"))
    }

    /// วิธีวางหินที่ใช้จริง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn method(&self) -> u8 {
        self.0.method.index()
    }

    /// สุ่มไปกี่ด่าน
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn tried(&self) -> u32 {
        self.0.tried
    }

    /// คัดทิ้งเพราะแต่ละเหตุผลกี่ด่าน
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn rejected(&self) -> Vec<u32> {
        self.0.rejected.to_vec()
    }

    /// ลำดับช่องที่วางหิน
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn order(&self) -> Vec<u32> {
        self.0.chosen.order.iter().map(|&c| c as u32).collect()
    }

    /// ลำดับช่องที่วางหนามแล้วตามด้วยหลุม
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn dangers(&self) -> Vec<u32> {
        self.0.chosen.dangers.iter().map(|&c| c as u32).collect()
    }

    /// จุดหยุดทุกจุดตามลำดับที่เจอ ชุดละสี่เลข ช่อง หัวใจ วงที่ มาจากช่อง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn stops(&self) -> Vec<u32> {
        let stops = &self.0.chosen.report.stops;
        stops
            .iter()
            .flat_map(|s| [s.cell as u32, s.hearts, s.depth, s.from as u32])
            .collect()
    }

    /// ทางสั้นที่สุด ชุดละสองเลข ช่อง หัวใจ
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn path(&self) -> Vec<u32> {
        let path = &self.0.chosen.path;
        path.iter().flat_map(|&(c, h)| [c as u32, h]).collect()
    }

    /// ด่านที่ถูกเลือก
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn chosen(&self) -> BoardView {
        BoardView::passed(&self.0.chosen)
    }

    /// ด่านที่ผ่านแต่แพ้
    #[wasm_bindgen(getter, js_name = runnersUp)]
    #[must_use]
    pub fn runners_up(&self) -> Vec<BoardView> {
        self.0.runners_up.iter().map(BoardView::passed).collect()
    }

    /// ตัวอย่างด่านที่ถูกคัดทิ้ง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn thrown(&self) -> Vec<BoardView> {
        let thrown = self.0.thrown.iter();
        thrown
            .map(|(b, why)| BoardView::bare(b, why.index()))
            .collect()
    }
}

/// เทียบวิธีวางหิน ได้ `[สุ่ม, ผ่าน, คัดทิ้งห้าเหตุผล, จุดหยุดรวม, ความลวงรวม]`
#[wasm_bindgen]
#[must_use]
pub fn survey(level: u8, method: u8, runs: u32, seed: u32) -> Vec<u32> {
    let level = Level::from_index(level).unwrap_or(Level::Easy);
    let method = Method::from_index(method).unwrap_or(Method::Scatter);
    let t = slide_core::survey::survey(level, method, runs, u64::from(seed));
    let mut out = vec![t.tried, t.passed];
    out.extend(t.rejected);
    out.extend([t.stops, t.decoys]);
    out
}
