//! ปั้นตัวละครและฉากเป็นตาข่ายสามเหลี่ยม
//!
//! ทุกชิ้นปั้นจากสนามระยะ (ระยะจากจุดหนึ่งถึงผิวของรูปทรง) แล้วหุ้มผิวด้วย [`skin`]
//! รอยต่อระหว่างลำตัวกับหัวจึงกลืนกันเหมือนปั้นดิน ไม่ใช่ลูกบอลวางซ้อน
//! แกน y ชี้ขึ้น ตัวละครหันหน้าไปทาง +z หนึ่งหน่วยเท่ากับหนึ่งช่องของกระดาน

mod field;
mod fish;
mod ground;
mod ice;
mod penguin;
mod pine;
mod rock;
mod skin;

pub use ground::ground;

/// จุดหรือทิศในสามมิติ และใช้เป็นสีแดง เขียว น้ำเงิน
pub type V3 = [f32; 3];

/// ตาข่ายหนึ่งชิ้น พร้อมส่งให้การ์ดจอ
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    /// ตำแหน่ง x y z เรียงต่อกัน
    pub positions: Vec<f32>,
    /// ทิศตั้งฉากกับผิว
    pub normals: Vec<f32>,
    /// สีแบบเชิงเส้น
    pub colors: Vec<f32>,
    /// สามเหลี่ยม ชุดละสามจุด
    pub indices: Vec<u32>,
}

impl Mesh {
    fn push(&mut self, at: V3, normal: V3, color: V3) {
        self.positions.extend(at);
        self.normals.extend(normal);
        self.colors.extend(color);
    }

    /// จำนวนจุด
    #[must_use]
    pub fn points(&self) -> usize {
        self.positions.len() / 3
    }
}

/// ชิ้นที่ปั้นได้
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// ลำตัว หัว ปาก และหางของเพนกวิน
    Body,
    /// ครีบแขนขวา แขนซ้ายใช้ชิ้นนี้กลับด้าน
    Wing,
    /// เท้าหนึ่งข้าง
    Foot,
    /// ตาเพนกวินสองข้าง
    Eyes,
    /// ผ้าพันคอ
    Scarf,
    /// ตัวปลาพร้อมครีบ
    Fish,
    /// ตาปลาสองข้าง
    FishEyes,
    /// หินมีหิมะคลุม
    Rock,
    /// ต้นสนมีหิมะเกาะ
    Pine,
    /// หนามน้ำแข็ง
    Spikes,
    /// ขอบหลุมที่แตก
    Rim,
    /// เนินหิมะปักเสา ที่อยู่ของปลา
    Mound,
}

impl Part {
    /// ทุกชิ้นตามลำดับเลขที่ส่งข้ามไปหน้าเว็บ
    pub const ALL: [Self; 12] = [
        Self::Body,
        Self::Wing,
        Self::Foot,
        Self::Eyes,
        Self::Scarf,
        Self::Fish,
        Self::FishEyes,
        Self::Rock,
        Self::Pine,
        Self::Spikes,
        Self::Rim,
        Self::Mound,
    ];

    /// ชิ้นจากเลข
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }
}

/// ปั้นหนึ่งชิ้น · `variant` ใช้กับหิน ต้นสน หนาม และหลุม เลขต่างกันได้ทรงต่างกัน
#[must_use]
pub fn sculpt(part: Part, variant: u32) -> Mesh {
    match part {
        Part::Body => penguin::body(),
        Part::Wing => penguin::wing(),
        Part::Foot => penguin::foot(),
        Part::Eyes => penguin::eyes(),
        Part::Scarf => penguin::scarf(),
        Part::Fish => fish::body(),
        Part::FishEyes => fish::eyes(),
        Part::Rock => rock::rock(variant),
        Part::Pine => pine::pine(variant),
        Part::Spikes => ice::spikes(variant),
        Part::Rim => ice::rim(variant),
        Part::Mound => ice::mound(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(part: Part, variant: u32) {
        let name = format!("{part:?} แบบ {variant}");
        let m = sculpt(part, variant);
        assert!(m.points() > 200, "{name} มีแค่ {} จุด", m.points());
        assert_eq!(m.positions.len(), m.normals.len());
        assert_eq!(m.positions.len(), m.colors.len());
        assert!(m.positions.iter().chain(&m.normals).all(|v| v.is_finite()));
        assert!(m.colors.iter().all(|c| (0.0..=1.0).contains(c)), "{name}");
        // ผิวปิดสนิท ทุกขอบต้องมีสามเหลี่ยมสองข้างที่เดินสวนกัน
        let mut edges = std::collections::HashSet::new();
        for &[a, b, c] in m.indices.as_chunks::<3>().0 {
            edges.extend([(a, b), (b, c), (c, a)]);
        }
        let open = edges.iter().filter(|(a, b)| !edges.contains(&(*b, *a)));
        assert_eq!(open.count(), 0, "{name} มีรู");
    }

    #[test]
    fn every_part_is_a_closed_clean_mesh() {
        for part in Part::ALL {
            // หินมีหกแบบ มากที่สุดในเกม ชิ้นที่มีแบบเดียวไม่สนเลขแบบ
            for variant in 0..6 {
                check(part, variant);
            }
        }
    }
}
