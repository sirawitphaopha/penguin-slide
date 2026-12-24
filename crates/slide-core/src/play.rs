//! สถานะตอนเล่นหนึ่งด่าน

use crate::board::{Dir, HEARTS, Run};
use crate::level::Candidate;
use crate::solve::best_dir;

/// ผลของการกดทิศหนึ่งครั้ง
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// ไถลไปได้ รายละเอียดอยู่ใน [`Run`]
    Slid(Run),
    /// ติดหินหรือขอบอยู่ ไม่นับครั้ง
    Blocked,
    /// จบด่านหรือตายไปแล้ว
    Over,
}

/// การเล่นหนึ่งรอบ
#[derive(Clone, Debug)]
pub struct Play {
    level: Candidate,
    now: Run,
    presses: u32,
    hints: u32,
    history: Vec<Run>,
    hinted: bool,
}

impl Play {
    /// เริ่มเล่นด่าน
    #[must_use]
    pub fn new(level: Candidate) -> Self {
        Self {
            now: Self::first(&level),
            level,
            presses: 0,
            hints: 0,
            history: Vec::new(),
            hinted: false,
        }
    }

    fn first(level: &Candidate) -> Run {
        Run {
            end: level.board.start,
            hearts: HEARTS,
            sunk: false,
        }
    }

    /// ด่านที่กำลังเล่น
    #[must_use]
    pub fn level(&self) -> &Candidate {
        &self.level
    }

    /// เพนกวินอยู่ช่องไหน หัวใจเหลือเท่าไหร่ จมน้ำหรือเปล่า
    #[must_use]
    pub fn now(&self) -> Run {
        self.now
    }

    /// กดไปแล้วกี่ครั้ง
    #[must_use]
    pub fn presses(&self) -> u32 {
        self.presses
    }

    /// ขอใบ้ไปแล้วกี่ครั้ง
    #[must_use]
    pub fn hints(&self) -> u32 {
        self.hints
    }

    /// ย้อนได้ไหม · ตายแล้วย้อนได้ ชนะแล้วย้อนไม่ได้
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.won() && !self.history.is_empty()
    }

    /// ถึงปลาแล้วและยังรอด
    #[must_use]
    pub fn won(&self) -> bool {
        self.now.alive() && self.now.end == self.level.board.goal
    }

    /// กดทิศหนึ่งครั้ง
    pub fn press(&mut self, dir: Dir) -> Press {
        if self.won() || !self.now.alive() {
            return Press::Over;
        }
        let board = &self.level.board;
        let run = board.slide(self.now.end, dir, self.now.hearts);
        if run.end == self.now.end {
            return Press::Blocked;
        }
        self.history.push(self.now);
        self.now = run;
        self.presses += 1;
        self.hinted = false;
        Press::Slid(run)
    }

    /// ย้อนหนึ่งครั้ง หัวใจกลับมาเท่าก่อนกด แต่ครั้งที่กดไปแล้วยังนับอยู่
    pub fn undo(&mut self) -> bool {
        if self.won() {
            return false;
        }
        let Some(back) = self.history.pop() else {
            return false;
        };
        self.now = back;
        self.hinted = false;
        true
    }

    /// เริ่มด่านเดิมใหม่
    pub fn restart(&mut self) {
        self.now = Self::first(&self.level);
        self.presses = 0;
        self.hints = 0;
        self.history.clear();
        self.hinted = false;
    }

    /// ทิศที่ควรกดต่อ · ขอซ้ำที่เดิมนับครั้งเดียว
    pub fn hint(&mut self) -> Option<Dir> {
        if !self.now.alive() {
            return None;
        }
        let c = &self.level;
        let dir = best_dir(&c.board, &c.report, self.now.end, self.now.hearts)?;
        if !self.hinted {
            self.hints += 1;
            self.hinted = true;
        }
        Some(dir)
    }

    /// ต้องกดอีกกี่ครั้งถึงปลา
    #[must_use]
    pub fn left(&self) -> Option<u32> {
        let report = &self.level.report;
        report.to_goal(self.now.end, self.now.hearts)
    }

    /// คะแนนเต็ม 100 = เฉลยที่สั้นที่สุด ÷ จำนวนครั้งที่กด · ยังไม่จบได้ 0
    #[must_use]
    pub fn score(&self) -> u32 {
        if !self.won() || self.presses == 0 {
            return 0;
        }
        self.level.best() * 100 / self.presses
    }
}

#[cfg(test)]
#[path = "play_tests.rs"]
mod tests;
