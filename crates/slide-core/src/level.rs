//! สุ่ม คัดทิ้ง และเลือกด่านที่ดีที่สุด

use crate::board::{Board, HEARTS, Tile};
use crate::code::MapCode;
use crate::place::{Method, Placed, add_dangers, crossed_cells, place};
use crate::rng::Rng;
use crate::solve::{Report, best_path, decoys, explore, explore_with};

/// ระดับความยาก
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// 7 × 7 เฉลย 4 ถึง 5 ครั้ง
    Easy,
    /// 9 × 9 เฉลย 6 ถึง 8 ครั้ง
    Medium,
    /// 11 × 11 เฉลย 9 ถึง 11 ครั้ง
    Hard,
    /// 13 × 13 เฉลย 12 ถึง 18 ครั้ง
    Extreme,
}

/// เงื่อนไขของระดับหนึ่ง
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// ช่องต่อด้าน
    pub side: usize,
    /// หินน้อยสุดกับมากสุด
    pub rocks: (usize, usize),
    /// หนามน้อยสุดกับมากสุด
    pub spikes: (usize, usize),
    /// หลุมน้อยสุดกับมากสุด
    pub holes: (usize, usize),
    /// เฉลยสั้นสุดกับยาวสุดที่ยอมรับ
    pub answer: (u32, u32),
}

impl Level {
    /// ทุกระดับ ง่ายไปยาก
    pub const ALL: [Self; 4] = [Self::Easy, Self::Medium, Self::Hard, Self::Extreme];

    /// เลขประจำระดับ
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Easy => 0,
            Self::Medium => 1,
            Self::Hard => 2,
            Self::Extreme => 3,
        }
    }

    /// ระดับจากเลข
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    /// วิธีวางหินเมื่อรหัสไม่ได้บังคับ · ระดับยากมากใช้เฉพาะวิธีที่ทำด่านได้ทุกเมล็ด
    fn favourite(self, rng: &mut Rng) -> Method {
        let pool: &[Method] = match self {
            Self::Extreme => &[Method::Scatter, Method::Spread, Method::Mirror],
            _ => &Method::ALL,
        };
        pool.get(rng.below(pool.len()))
            .copied()
            .unwrap_or(Method::Scatter)
    }

    /// เงื่อนไขของระดับนี้
    #[must_use]
    pub fn rules(self) -> Rules {
        let (side, rocks, spikes, holes, answer) = match self {
            Self::Easy => (7, (7, 10), (1, 2), (1, 1), (4, 5)),
            Self::Medium => (9, (12, 17), (2, 3), (1, 2), (6, 8)),
            Self::Hard => (11, (17, 25), (3, 4), (2, 3), (9, 11)),
            Self::Extreme => (13, (22, 34), (3, 5), (3, 4), (12, 18)),
        };
        Rules {
            side,
            rocks,
            spikes,
            holes,
            answer,
        }
    }
}

/// หินมากหรือน้อยในช่วงของระดับนั้น
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Density {
    /// ทั้งช่วง ให้เมล็ดเลือก
    Any,
    /// ค่อนไปทางน้อย
    Sparse,
    /// กลาง ๆ
    Middle,
    /// ค่อนไปทางมาก
    Dense,
}

impl Density {
    /// ทุกแบบ
    pub const ALL: [Self; 4] = [Self::Any, Self::Sparse, Self::Middle, Self::Dense];

    /// เลขประจำแบบ
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Any => 0,
            Self::Sparse => 1,
            Self::Middle => 2,
            Self::Dense => 3,
        }
    }

    /// แบบจากเลข
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    /// ช่วงจำนวนหินหลังแบ่งสามส่วน
    #[must_use]
    pub fn range(self, (low, high): (usize, usize)) -> (usize, usize) {
        let third = (high.saturating_sub(low) + 1) / 3;
        match self {
            Self::Any => (low, high),
            Self::Sparse => (low, low + third.saturating_sub(1)),
            Self::Middle => (low + third, high.saturating_sub(third)),
            Self::Dense => (high - third.saturating_sub(1), high),
        }
    }
}

/// ทำไมด่านที่สุ่มได้ถูกคัดทิ้ง
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reject {
    /// ไปไม่ถึงปลา
    NoWay,
    /// ถึงเร็วเกินไป
    TooShort,
    /// ไกลเกินระดับนี้
    TooLong,
    /// มีจุดที่ยังรอดแต่ไปต่อถึงปลาไม่ได้แล้ว
    Trap,
    /// หนามหรือหลุมไม่อยู่บนทางไหนเลย ไม่มีอะไรให้ระวัง
    Tame,
}

impl Reject {
    /// ทุกเหตุผลตามลำดับที่ตรวจ
    pub const ALL: [Self; 5] = [
        Self::NoWay,
        Self::TooShort,
        Self::TooLong,
        Self::Trap,
        Self::Tame,
    ];

    /// เลขประจำเหตุผล
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::NoWay => 0,
            Self::TooShort => 1,
            Self::TooLong => 2,
            Self::Trap => 3,
            Self::Tame => 4,
        }
    }
}

/// ด่านหนึ่งด่านที่ผ่านการตรวจ พร้อมตัวเลขของมัน
#[derive(Clone, Debug)]
pub struct Candidate {
    /// กระดาน
    pub board: Board,
    /// ลำดับที่วางหิน
    pub order: Vec<usize>,
    /// ลำดับที่วางหนามแล้วตามด้วยหลุม
    pub dangers: Vec<usize>,
    /// ผลการไล่ทาง
    pub report: Report,
    /// ทางสั้นที่สุด แต่ละจุดคือช่องกับหัวใจที่เหลือ
    pub path: Vec<(usize, u32)>,
    /// ความลวงของทางสั้นที่สุด ดู [`decoys`]
    pub decoys: u32,
}

impl Candidate {
    /// ย่อเป็นตัวเลขไว้ส่งข้ามเธรด อ่านกลับด้วย [`Candidate::unpack`]
    #[must_use]
    pub fn pack(&self) -> Vec<u32> {
        let spikes = self.board.count(Tile::Spikes);
        let head = [
            self.board.side(),
            self.board.start,
            self.board.goal,
            self.order.len(),
            spikes,
        ];
        head.iter()
            .chain(&self.order)
            .chain(&self.dangers)
            .map(|&n| n as u32)
            .collect()
    }

    /// สร้างด่านกลับจากตัวเลข แล้วหาเฉลยใหม่ · ตัวเลขเสียหรือไม่มีทางไปถึงปลาได้ `None`
    #[must_use]
    pub fn unpack(data: &[u32]) -> Option<Self> {
        let mut read = data.iter().map(|&n| n as usize);
        let (side, start, goal) = (read.next()?, read.next()?, read.next()?);
        let (rocks, spikes) = (read.next()?, read.next()?);
        if !(3..=32).contains(&side) {
            return None;
        }
        let mut board = Board::empty(side);
        (board.start, board.goal) = (start, goal);
        let order: Vec<usize> = read.by_ref().take(rocks).collect();
        let dangers: Vec<usize> = read.collect();
        for &cell in &order {
            board.put(cell, Tile::Rock).then_some(())?;
        }
        for (i, &cell) in dangers.iter().enumerate() {
            let tile = if i < spikes { Tile::Spikes } else { Tile::Hole };
            board.put(cell, tile).then_some(())?;
        }
        if board.tile(start) != Tile::Ice || board.tile(goal) != Tile::Ice {
            return None;
        }
        Self::of(board, order, dangers)
    }

    fn of(board: Board, order: Vec<usize>, dangers: Vec<usize>) -> Option<Self> {
        let report = explore(&board);
        report.to_goal(board.start, HEARTS)?;
        let path = best_path(&board, &report);
        Some(Self {
            decoys: decoys(&board, &report, &path),
            board,
            order,
            dangers,
            report,
            path,
        })
    }

    /// จำนวนครั้งของเฉลย
    #[must_use]
    pub fn best(&self) -> u32 {
        self.path.len().saturating_sub(1) as u32
    }

    /// คะแนนความน่าเล่น ทางหลอกมีน้ำหนักมากกว่าจำนวนจุดหยุด
    #[must_use]
    pub fn charm(&self) -> u32 {
        self.decoys * 10 + self.report.stops.len() as u32
    }
}

/// ผลของการทำด่านจากรหัสหนึ่งรหัส
#[derive(Clone, Debug)]
pub struct Made {
    /// รหัสที่ใช้
    pub code: MapCode,
    /// วิธีวางหินที่ใช้จริง
    pub method: Method,
    /// ด่านที่ถูกเลือก
    pub chosen: Candidate,
    /// ด่านที่ผ่านเกณฑ์แต่แพ้ เรียงตามที่เจอ
    pub runners_up: Vec<Candidate>,
    /// ตัวอย่างด่านที่ถูกคัดทิ้ง
    pub thrown: Vec<(Board, Reject)>,
    /// คัดทิ้งเพราะแต่ละเหตุผลกี่ด่าน ตามลำดับ [`Reject::ALL`]
    pub rejected: [u32; 5],
    /// สุ่มไปทั้งหมดกี่ด่าน
    pub tried: u32,
}

/// ผ่านเกณฑ์กี่ด่านแล้วค่อยเลือกตัวที่ดีที่สุด
const FINALISTS: usize = 4;
/// สุ่มมากสุดกี่ด่าน เกินนี้ใช้ที่มีอยู่
const MAX_TRIES: u32 = 12_000;
/// เก็บตัวอย่างที่ถูกคัดทิ้งเหตุผลละกี่ด่าน
const SAMPLES: usize = 2;

/// ลองย้ายหนามกับหลุมกี่แบบบนหินชุดเดียวกันก่อนทิ้ง
const DANGER_TRIES: usize = 14;

/// สุ่มหนึ่งด่านแล้วตรวจ
///
/// ตรวจสองชั้น ชั้นแรกดูหินล้วนซึ่งเร็ว ผ่านแล้วค่อยลองวางหนามกับหลุมหลายแบบบนหินชุดเดิม
///
/// # Errors
/// คืนกระดานกับเหตุผลที่ไม่ผ่าน
pub fn attempt(
    method: Method,
    rules: &Rules,
    rocks: usize,
    rng: &mut Rng,
) -> Result<Candidate, (Board, Reject)> {
    let Placed { board, order } = place(method, rules.side, rocks, rng);
    let bare = explore_with(&board, 1);
    // หลุมทำให้ทางยาวขึ้นได้ ไม่มีวันสั้นลง หินล้วนจึงสั้นกว่าเกณฑ์ได้นิดหน่อย
    let loose = (rules.answer.0.saturating_sub(2), rules.answer.1);
    if let Some(why) = refuse(bare.to_goal(board.start, 1), bare.traps, loose) {
        return Err((board, why));
    }

    let spots = crossed_cells(&board, &bare.stops);
    let mut last = Reject::Tame;
    let mut worst = board.clone();
    for _ in 0..DANGER_TRIES {
        let mut tried = board.clone();
        let spikes = rng.between(rules.spikes.0, rules.spikes.1);
        let holes = rng.between(rules.holes.0, rules.holes.1);
        let dangers = add_dangers(&mut tried, spots.clone(), spikes, holes, rng);
        let report = explore(&tried);
        let best = report.to_goal(tried.start, HEARTS);
        let tame = report.drownings == 0 || report.stings == 0;
        match refuse(best, report.traps, rules.answer).or(tame.then_some(Reject::Tame)) {
            Some(why) => {
                last = why;
                worst = tried;
            }
            None => {
                let path = best_path(&tried, &report);
                return Ok(Candidate {
                    decoys: decoys(&tried, &report, &path),
                    board: tried,
                    order,
                    dangers,
                    report,
                    path,
                });
            }
        }
    }
    Err((worst, last))
}

fn refuse(best: Option<u32>, traps: usize, answer: (u32, u32)) -> Option<Reject> {
    match best {
        None => Some(Reject::NoWay),
        Some(n) if n < answer.0 => Some(Reject::TooShort),
        Some(n) if n > answer.1 => Some(Reject::TooLong),
        Some(_) if traps > 0 => Some(Reject::Trap),
        Some(_) => None,
    }
}

/// ทำด่านจากรหัส · รหัสเดิมได้ด่านเดิมเสมอ
///
/// คืน `None` เมื่อสุ่มจนครบแล้วไม่มีด่านไหนผ่านเลย เกิดได้กับวิธีที่บังคับเองบางเมล็ด
#[must_use]
pub fn make(code: MapCode) -> Option<Made> {
    let rules = code.level.rules();
    let mut rng = Rng::new(u64::from(code.seed) ^ (u64::from(code.level.index()) << 40));
    let method = code
        .method
        .unwrap_or_else(|| code.level.favourite(&mut rng));
    let (low, high) = code.density.range(rules.rocks);

    let mut finalists: Vec<Candidate> = Vec::with_capacity(FINALISTS);
    let mut thrown: Vec<(Board, Reject)> = Vec::new();
    let mut rejected = [0; 5];
    let mut tried = 0;
    while finalists.len() < FINALISTS && tried < MAX_TRIES {
        tried += 1;
        let rocks = rng.between(low, high);
        match attempt(method, &rules, rocks, &mut rng) {
            Ok(good) => finalists.push(good),
            Err((board, why)) => {
                if let Some(count) = rejected.get_mut(usize::from(why.index())) {
                    *count += 1;
                }
                if thrown.iter().filter(|(_, w)| *w == why).count() < SAMPLES {
                    thrown.push((board, why));
                }
            }
        }
    }

    // เท่ากันเอาตัวที่เจอก่อน ผลจึงไม่ขึ้นกับลำดับการเปรียบเทียบ
    let mut winner = 0;
    for (i, c) in finalists.iter().enumerate() {
        if finalists.get(winner).is_some_and(|w| c.charm() > w.charm()) {
            winner = i;
        }
    }
    if finalists.is_empty() {
        return None;
    }
    let chosen = finalists.remove(winner);
    Some(Made {
        code,
        method,
        chosen,
        runners_up: finalists,
        thrown,
        rejected,
        tried,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(level: Level, method: Option<Method>, seed: u32) -> MapCode {
        MapCode {
            level,
            method,
            density: Density::Any,
            seed,
        }
    }

    #[test]
    fn every_made_level_keeps_its_promise() {
        for level in Level::ALL {
            let rules = level.rules();
            for seed in 0..60 {
                let made = make(code(level, None, seed)).unwrap();
                let c = &made.chosen;
                assert!((rules.answer.0..=rules.answer.1).contains(&c.best()));
                assert_eq!(c.report.traps, 0);
                assert_eq!(c.path.first(), Some(&(c.board.start, HEARTS)));
                assert_eq!(c.path.last().map(|p| p.0), Some(c.board.goal));
                assert!(c.path.iter().all(|p| p.1 > 0));
                assert!(c.report.drownings > 0 && c.report.stings > 0);
                assert!(made.runners_up.iter().all(|r| r.charm() <= c.charm()));
                let sum: u32 = made.rejected.iter().sum();
                assert_eq!(sum + made.runners_up.len() as u32 + 1, made.tried);
            }
        }
    }

    #[test]
    fn the_same_code_gives_the_same_map() {
        for seed in [0, 9, 12_345, 67_108_863] {
            let a = make(code(Level::Hard, None, seed)).unwrap();
            let b = make(code(Level::Hard, None, seed)).unwrap();
            assert_eq!(a.chosen.board, b.chosen.board);
            assert_eq!(a.tried, b.tried);
        }
    }

    #[test]
    fn packing_keeps_the_whole_level() {
        for seed in 0..30 {
            let made = make(code(Level::Medium, None, seed)).unwrap();
            let back = Candidate::unpack(&made.chosen.pack()).unwrap();
            assert_eq!(back.board, made.chosen.board);
            assert_eq!(back.path, made.chosen.path);
            assert_eq!(back.dangers, made.chosen.dangers);
        }
        assert!(Candidate::unpack(&[]).is_none());
        assert!(
            Candidate::unpack(&[7, 0, 1, 1, 0, 0]).is_none(),
            "หินทับจุดเริ่ม"
        );
        assert!(
            Candidate::unpack(&[7, 0, 90, 0, 0]).is_none(),
            "ปลาอยู่นอกกระดาน"
        );
        assert!(Candidate::unpack(&[u32::MAX, 0, 1, 0, 0]).is_none());
    }

    #[test]
    fn every_method_can_make_every_level() {
        for level in Level::ALL {
            for method in Method::ALL {
                let ok = (0..4).filter(|&s| make(code(level, Some(method), s)).is_some());
                assert!(ok.count() > 0, "{level:?} {method:?}");
            }
        }
    }

    #[test]
    fn density_splits_the_range_without_a_gap() {
        for level in Level::ALL {
            let whole = level.rules().rocks;
            let (a, b, c) = (
                Density::Sparse.range(whole),
                Density::Middle.range(whole),
                Density::Dense.range(whole),
            );
            assert_eq!((a.0, c.1), whole);
            assert_eq!((a.1 + 1, b.1 + 1), (b.0, c.0), "{level:?}");
        }
    }
}
