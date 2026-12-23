//! เสียงประกอบทุกจังหวะของเกม

use super::tone::noise;
use super::{Clip, moves, taps};
use crate::rng::Rng;

/// เสียงประกอบ
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    /// กดปุ่ม ก้อนน้ำแข็งกระทบกัน
    Press,
    /// ชี้ปุ่ม
    Hover,
    /// ไถลบนน้ำแข็ง
    Slide,
    /// ชนหินหรือขอบแล้วหยุด
    Thud,
    /// กดทิศที่ติดอยู่
    Stuck,
    /// ผ่านหนาม
    Sting,
    /// ตกน้ำ
    Splash,
    /// หัวใจหมด
    Faint,
    /// ได้ปลา
    Win,
    /// ก้อนคะแนนไถลมาชน
    Clack,
    /// ใบ้
    Hint,
    /// ย้อน
    Undo,
    /// แมพใหม่
    Deal,
    /// แผ่นหน้าไถลเข้า
    Sheet,
    /// เก็บแมพ ประทับแสตมป์
    Stamp,
    /// นำแมพออก
    Tear,
    /// คัดลอกรหัส
    Copy,
    /// ทำไม่ได้หรือรหัสผิด
    Wrong,
    /// เพนกวินทัก
    Hello,
    /// เพนกวินสะบัดขน
    Ruffle,
    /// เพนกวินซอยเท้า
    Patter,
    /// วางหินในหน้าเบื้องหลัง
    Rock,
    /// วางหนามหรือหลุมในหน้าเบื้องหลัง
    Danger,
    /// ไล่ทางหนึ่งวง
    Ping,
}

impl Cue {
    /// ทุกเสียงตามลำดับเลขที่ส่งข้ามไปหน้าเว็บ
    pub const ALL: [Self; 24] = [
        Self::Press,
        Self::Hover,
        Self::Slide,
        Self::Thud,
        Self::Stuck,
        Self::Sting,
        Self::Splash,
        Self::Faint,
        Self::Win,
        Self::Clack,
        Self::Hint,
        Self::Undo,
        Self::Deal,
        Self::Sheet,
        Self::Stamp,
        Self::Tear,
        Self::Copy,
        Self::Wrong,
        Self::Hello,
        Self::Ruffle,
        Self::Patter,
        Self::Rock,
        Self::Danger,
        Self::Ping,
    ];

    /// เสียงจากเลข
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }
}

/// ทำเสียงหนึ่งเสียง `variant` ต่างกันได้เสียงต่างกันเล็กน้อย เล่นซ้ำบ่อยจะได้ไม่น่าเบื่อ
#[must_use]
pub fn cue(kind: Cue, variant: u32) -> Clip {
    let mut rng = Rng::new((kind as u64) << 32 | u64::from(variant));
    // เพี้ยนขึ้นลงไม่เกินครึ่งเสียง
    let bend = 1.0 + noise(&mut rng) * 0.05;
    let r = &mut rng;
    let (mut c, peak) = match kind {
        Cue::Press => taps::press(bend, r),
        Cue::Hover => taps::hover(bend),
        Cue::Slide => moves::slide(bend, r),
        Cue::Thud => moves::thud(bend, r),
        Cue::Stuck => moves::stuck(bend),
        Cue::Sting => moves::sting(bend, r),
        Cue::Splash => moves::splash(r),
        Cue::Faint => moves::faint(),
        Cue::Win => moves::win(r),
        Cue::Clack => taps::clack(bend),
        Cue::Hint => taps::hint(),
        Cue::Undo => taps::undo(r),
        Cue::Deal => taps::deal(r),
        Cue::Sheet => taps::sheet(r),
        Cue::Stamp => taps::stamp(r),
        Cue::Tear => taps::tear(r),
        Cue::Copy => taps::copy(),
        Cue::Wrong => taps::wrong(),
        Cue::Hello => moves::hello(bend),
        Cue::Ruffle => moves::ruffle(r),
        Cue::Patter => moves::patter(bend, r),
        Cue::Rock => taps::rock(bend, r),
        Cue::Danger => taps::danger(bend),
        Cue::Ping => taps::ping(variant),
    };
    c.level(peak);
    c
}
