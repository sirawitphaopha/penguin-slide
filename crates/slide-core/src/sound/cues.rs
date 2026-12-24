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

#[cfg(test)]
mod tests {
    use super::super::gauge::{loudest, peak};
    use super::*;

    #[test]
    fn numbers_match_the_order() {
        for (i, kind) in Cue::ALL.into_iter().enumerate() {
            assert_eq!((kind as usize, Cue::from_index(i as u8)), (i, Some(kind)));
        }
        assert_eq!(Cue::from_index(24), None);
    }

    #[test]
    fn the_same_cue_is_the_same_sound() {
        for kind in Cue::ALL {
            assert!(cue(kind, 1).left == cue(kind, 1).left, "{kind:?}");
        }
    }

    #[test]
    fn cues_heard_often_have_real_variety() {
        for kind in [
            Cue::Press,
            Cue::Hover,
            Cue::Slide,
            Cue::Thud,
            Cue::Stuck,
            Cue::Sting,
            Cue::Clack,
            Cue::Hello,
            Cue::Patter,
            Cue::Rock,
            Cue::Danger,
            Cue::Ping,
        ] {
            assert!(cue(kind, 0).left != cue(kind, 1).left, "{kind:?}");
        }
    }

    #[test]
    fn quiet_things_are_quieter_than_big_things() {
        let loud = |kind| {
            let c = cue(kind, 0);
            peak(&c.left).max(peak(&c.right))
        };
        assert!(loud(Cue::Hover) < loud(Cue::Press) * 0.5);
        assert!(loud(Cue::Patter) < loud(Cue::Thud) * 0.5);
        assert!(loud(Cue::Slide) < loud(Cue::Sting));
        assert!(
            Cue::ALL.into_iter().all(|k| loud(k) <= 0.73),
            "เผื่อที่ให้เสียงซ้อนกัน"
        );
    }

    #[test]
    fn searching_further_rings_higher() {
        let notes: Vec<f32> = (0..16).map(|v| loudest(&cue(Cue::Ping, v).left)).collect();
        assert!(notes.windows(2).all(|w| w[1] > w[0]), "{notes:?}");
        // ไล่ทางไกลเกินบันไดเสียงแล้วค้างที่ตัวสูงสุด ไม่ล้น
        assert_eq!(
            loudest(&cue(Cue::Ping, 21).left),
            loudest(&cue(Cue::Ping, 9_999).left)
        );
    }

    #[test]
    fn every_name_gives_its_own_sound() {
        // ความยาวกับความดังของแต่ละเหตุการณ์ สลับกันเมื่อไหร่คู่ตัวเลขไม่ตรง
        let want = [
            (Cue::Press, 0.22, 0.5),
            (Cue::Hover, 0.09, 0.16),
            (Cue::Slide, 1.8, 0.34),
            (Cue::Thud, 0.4, 0.72),
            (Cue::Stuck, 0.34, 0.5),
            (Cue::Sting, 0.9, 0.7),
            (Cue::Splash, 1.9, 0.7),
            (Cue::Faint, 1.7, 0.7),
            (Cue::Win, 3.0, 0.7),
            (Cue::Clack, 0.3, 0.7),
            (Cue::Hint, 1.3, 0.5),
            (Cue::Undo, 0.42, 0.42),
            (Cue::Deal, 1.2, 0.55),
            (Cue::Sheet, 0.95, 0.55),
            (Cue::Stamp, 0.75, 0.7),
            (Cue::Tear, 0.42, 0.5),
            (Cue::Copy, 0.3, 0.4),
            (Cue::Wrong, 0.42, 0.42),
            (Cue::Hello, 0.62, 0.4),
            (Cue::Ruffle, 1.0, 0.3),
            (Cue::Patter, 0.12, 0.2),
            (Cue::Rock, 0.3, 0.5),
            (Cue::Danger, 0.8, 0.45),
            (Cue::Ping, 0.7, 0.36),
        ];
        for (kind, seconds, loud) in want {
            let c = cue(kind, 0);
            let top = peak(&c.left).max(peak(&c.right));
            assert!(
                (c.seconds() - seconds).abs() < 0.001,
                "{kind:?} ยาว {}",
                c.seconds()
            );
            assert!((top - loud).abs() < 0.001, "{kind:?} ดัง {top}");
        }
        // คู่เดียวที่ยาวและดังเท่ากัน แยกด้วยเสียงทุ้มแหลม
        assert!(loudest(&cue(Cue::Wrong, 0).left) < 260.0);
        assert!(loudest(&cue(Cue::Undo, 0).left) > 260.0);
    }
}
