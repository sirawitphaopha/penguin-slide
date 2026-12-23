//! ตัวสุ่มที่ให้ลำดับเดิมทุกครั้งเมื่อเริ่มจากเลขเดิม (SplitMix64)
//!
//! ห้ามเปลี่ยนสูตร รหัสแมพที่คนเก็บไว้จะกลายเป็นด่านอื่นทั้งหมด

/// ตัวสุ่มหนึ่งตัว
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    /// เริ่มจากเลขเมล็ด
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// เลข 64 บิตตัวถัดไป
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// เลขตั้งแต่ 0 ถึงก่อน `end` · `end` เป็นศูนย์ได้ 0
    pub fn below(&mut self, end: usize) -> usize {
        let high = self.next_u64() >> 32;
        ((high * end as u64) >> 32) as usize
    }

    /// เลขตั้งแต่ `low` ถึง `high` รวมปลายทั้งสอง
    pub fn between(&mut self, low: usize, high: usize) -> usize {
        low + self.below(high.saturating_sub(low) + 1)
    }

    /// เศษส่วนตั้งแต่ 0 ถึงก่อน 1
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_the_known_sequence() {
        // ค่าอ้างอิงของ SplitMix64 เมล็ด 0 · เปลี่ยนเมื่อไหร่รหัสแมพเก่าใช้ไม่ได้
        let mut r = Rng::new(0);
        assert_eq!(r.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(r.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    }

    #[test]
    fn below_and_between_stay_in_range() {
        let mut r = Rng::new(7);
        for _ in 0..5_000 {
            assert!(r.below(9) < 9);
            assert!((3..=6).contains(&r.between(3, 6)));
            assert!((0.0..1.0).contains(&r.unit()));
        }
        assert_eq!(r.below(0), 0);
    }
}
