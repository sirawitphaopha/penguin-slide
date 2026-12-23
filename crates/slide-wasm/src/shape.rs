//! ตาข่ายสามมิติที่ส่งให้การ์ดจอ

use slide_core::model::{self, Mesh, Part};
use wasm_bindgen::prelude::*;

/// ตาข่ายหนึ่งชิ้น
#[wasm_bindgen]
pub struct Shape(Mesh);

#[wasm_bindgen]
impl Shape {
    /// ตำแหน่ง
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn positions(&self) -> Vec<f32> {
        self.0.positions.clone()
    }

    /// ทิศตั้งฉาก
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn normals(&self) -> Vec<f32> {
        self.0.normals.clone()
    }

    /// สี
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn colors(&self) -> Vec<f32> {
        self.0.colors.clone()
    }

    /// สามเหลี่ยม
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn indices(&self) -> Vec<u32> {
        self.0.indices.clone()
    }
}

/// ปั้นหนึ่งชิ้นตามเลขของ [`Part::ALL`]
#[wasm_bindgen]
#[must_use]
pub fn sculpt(part: u8, variant: u32) -> Option<Shape> {
    Part::from_index(part).map(|p| Shape(model::sculpt(p, variant)))
}

/// ทุ่งหิมะรอบกระดานด้านละ `side` ช่อง
#[wasm_bindgen]
#[must_use]
pub fn ground(side: u32) -> Shape {
    Shape(model::ground(side.clamp(3, 32) as usize))
}
