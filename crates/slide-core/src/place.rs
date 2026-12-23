//! วิธีวางหิน แต่ละวิธีให้ด่านนิสัยต่างกัน

use crate::board::{Board, Dir, HEARTS, Tile};
use crate::rng::Rng;
use crate::solve::Stop;

/// วิธีวางหิน
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// โปรยทั่วกระดานแบบไม่เลือกที่
    Scatter,
    /// เว้นระยะ หินไม่กองติดกัน
    Spread,
    /// จับกลุ่มเป็นกองหิน
    Cluster,
    /// ลองไถลจริงก่อน แล้ววางหินไว้ตรงที่อยากให้หยุด
    Trail,
    /// ซ้ายขวาเหมือนกันเหมือนส่องกระจก
    Mirror,
}

impl Method {
    /// ทุกวิธีตามลำดับเลขประจำวิธี
    pub const ALL: [Self; 5] = [
        Self::Scatter,
        Self::Spread,
        Self::Cluster,
        Self::Trail,
        Self::Mirror,
    ];

    /// เลขประจำวิธี เริ่มที่ 0
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Scatter => 0,
            Self::Spread => 1,
            Self::Cluster => 2,
            Self::Trail => 3,
            Self::Mirror => 4,
        }
    }

    /// วิธีจากเลข
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }
}

/// กระดานที่วางเสร็จ พร้อมลำดับที่วางหินแต่ละก้อน
#[derive(Clone, Debug)]
pub struct Placed {
    /// กระดาน
    pub board: Board,
    /// ช่องของหินตามลำดับที่วาง
    pub order: Vec<usize>,
}

/// วางหิน `rocks` ก้อนบนกระดานด้านละ `side` ช่อง แล้วเลือกจุดเริ่มกับที่อยู่ของปลา
#[must_use]
pub fn place(method: Method, side: usize, rocks: usize, rng: &mut Rng) -> Placed {
    let mut p = Placed {
        board: Board::empty(side),
        order: Vec::with_capacity(rocks),
    };
    match method {
        Method::Scatter => scatter(&mut p, rocks, rng),
        Method::Spread => spread(&mut p, rocks, rng),
        Method::Cluster => cluster(&mut p, rocks, rng),
        Method::Mirror => mirror(&mut p, rocks, rng),
        Method::Trail => {
            trail(&mut p, rocks, rng);
            return p;
        }
    }
    pick_ends(&mut p.board, rng);
    p
}

fn put(p: &mut Placed, cell: usize) {
    if p.board.put(cell, Tile::Rock) {
        p.order.push(cell);
    }
}

/// จำนวนรอบสูงสุดที่ยอมลอง กันวนไม่จบเมื่อกระดานเต็ม
fn patience(p: &Placed) -> usize {
    p.board.cells() * 8
}

fn scatter(p: &mut Placed, rocks: usize, rng: &mut Rng) {
    for _ in 0..patience(p) {
        if p.order.len() >= rocks {
            break;
        }
        let cell = rng.below(p.board.cells());
        put(p, cell);
    }
}

fn spread(p: &mut Placed, rocks: usize, rng: &mut Rng) {
    for _ in 0..patience(p) {
        if p.order.len() >= rocks {
            break;
        }
        // จับสลากห้าช่อง เอาช่องที่ไกลจากหินก้อนอื่นที่สุด
        let mut best = (0, rng.below(p.board.cells()));
        for _ in 0..5 {
            let cell = rng.below(p.board.cells());
            let gap = p
                .order
                .iter()
                .map(|&r| p.board.distance(r, cell))
                .min()
                .unwrap_or(usize::MAX);
            if gap > best.0 {
                best = (gap, cell);
            }
        }
        put(p, best.1);
    }
}

fn cluster(p: &mut Placed, rocks: usize, rng: &mut Rng) {
    let piles = rng.between(3, 5);
    let hearts: Vec<usize> = (0..piles).map(|_| rng.below(p.board.cells())).collect();
    for _ in 0..patience(p) {
        if p.order.len() >= rocks {
            break;
        }
        let Some(&heart) = hearts.get(rng.below(piles)) else {
            break;
        };
        // เดินมั่วออกจากใจกลางกองไม่กี่ก้าว
        let mut cell = heart;
        for _ in 0..rng.between(0, 4) {
            if let Some(dir) = Dir::ALL.get(rng.below(4))
                && let Some(next) = p.board.next(cell, *dir)
            {
                cell = next;
            }
        }
        put(p, cell);
    }
}

fn mirror(p: &mut Placed, rocks: usize, rng: &mut Rng) {
    let side = p.board.side();
    for _ in 0..patience(p) {
        if p.order.len() >= rocks {
            break;
        }
        let cell = rng.below(p.board.cells());
        let twin = cell - cell % side + (side - 1 - cell % side);
        put(p, cell);
        put(p, twin);
    }
}

fn trail(p: &mut Placed, rocks: usize, rng: &mut Rng) {
    let cells = p.board.cells();
    let side = p.board.side();
    let mut crossed = vec![false; cells];
    let mut at = rng.below(cells);
    p.board.start = at;
    // ยังไม่มีปลา ตั้งไว้นอกกระดานก่อน การไถลจะได้ไม่หยุดกลางทาง
    p.board.goal = cells;
    if let Some(c) = crossed.get_mut(at) {
        *c = true;
    }
    for _ in 0..rocks * 3 {
        if p.order.len() + 2 >= rocks {
            break;
        }
        let Some(&dir) = Dir::ALL.get(rng.below(4)) else {
            break;
        };
        let want = rng.between(1, side.saturating_sub(1).max(1));
        let mut path = Vec::new();
        let mut tip = at;
        while path.len() < want {
            match p.board.next(tip, dir) {
                Some(next) if !p.board.is_rock(next) => {
                    tip = next;
                    path.push(next);
                }
                _ => break,
            }
        }
        // หินที่จะใช้หยุดต้องไม่ขวางทางที่เคยผ่าน
        if let Some(stopper) = p.board.next(tip, dir)
            && !p.board.is_rock(stopper)
        {
            if crossed.get(stopper).copied().unwrap_or(true) {
                continue;
            }
            put(p, stopper);
        }
        for cell in path {
            if let Some(c) = crossed.get_mut(cell) {
                *c = true;
            }
        }
        at = tip;
    }
    p.board.goal = at;
    // ที่เหลือโปรยนอกทางเดิน เป็นหินหลอก
    for _ in 0..patience(p) {
        if p.order.len() >= rocks {
            break;
        }
        let cell = rng.below(cells);
        if !crossed.get(cell).copied().unwrap_or(true) {
            put(p, cell);
        }
    }
}

/// ช่องที่เพนกวินไถลผ่านจริง วางหนามหรือหลุมที่อื่นไม่มีใครเจอ
#[must_use]
pub fn crossed_cells(board: &Board, stops: &[Stop]) -> Vec<usize> {
    let mut crossed = vec![false; board.cells()];
    for stop in stops {
        for dir in Dir::ALL {
            let end = board.slide(stop.cell, dir, HEARTS).end;
            let mut at = stop.cell;
            while at != end
                && let Some(next) = board.next(at, dir)
            {
                at = next;
                if let Some(c) = crossed.get_mut(at) {
                    *c = true;
                }
            }
        }
    }
    (0..board.cells())
        .filter(|&c| crossed.get(c).copied().unwrap_or(false))
        .filter(|&c| c != board.start && c != board.goal)
        .collect()
}

/// วางหนามกับหลุมลงช่องที่เลือกจาก `spots` คืนช่องที่วางตามลำดับ หนามก่อนหลุม
pub fn add_dangers(
    board: &mut Board,
    mut spots: Vec<usize>,
    spikes: usize,
    holes: usize,
    rng: &mut Rng,
) -> Vec<usize> {
    let mut order = Vec::with_capacity(spikes + holes);
    for i in 0..spikes + holes {
        if spots.is_empty() {
            break;
        }
        let cell = spots.swap_remove(rng.below(spots.len()));
        let tile = if i < spikes { Tile::Spikes } else { Tile::Hole };
        if board.put(cell, tile) {
            order.push(cell);
        }
    }
    order
}

fn pick_ends(board: &mut Board, rng: &mut Rng) {
    let free: Vec<usize> = (0..board.cells()).filter(|&c| !board.is_rock(c)).collect();
    let first = rng.below(free.len());
    let mut second = rng.below(free.len().saturating_sub(1));
    if second >= first {
        second += 1;
    }
    board.start = free.get(first).copied().unwrap_or(0);
    board.goal = free.get(second).copied().unwrap_or(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solve::explore_with;

    #[test]
    fn every_method_keeps_the_ends_free_and_the_order_true() {
        for method in Method::ALL {
            for seed in 0..300 {
                let p = place(method, 9, 14, &mut Rng::new(seed));
                assert!(!p.board.is_rock(p.board.start), "{method:?} {seed}");
                assert!(!p.board.is_rock(p.board.goal), "{method:?} {seed}");
                let on_board = p.board.count(Tile::Rock);
                assert_eq!(on_board, p.order.len(), "{method:?} {seed}");
                assert!(
                    (12..=15).contains(&on_board),
                    "{method:?} {seed} ได้ {on_board}"
                );
            }
        }
    }

    #[test]
    fn mirror_is_the_same_on_both_sides() {
        let p = place(Method::Mirror, 9, 14, &mut Rng::new(5));
        for cell in 0..81 {
            assert_eq!(
                p.board.is_rock(cell),
                p.board.is_rock(cell - cell % 9 + 8 - cell % 9)
            );
        }
    }

    #[test]
    fn spread_leaves_wider_gaps_than_scatter() {
        let gaps = |m| -> usize {
            (0..200)
                .map(|s| {
                    let p = place(m, 11, 18, &mut Rng::new(s));
                    p.order
                        .iter()
                        .map(|&a| {
                            let others = p.order.iter().filter(|&&b| b != a);
                            others.map(|&b| p.board.distance(a, b)).min().unwrap()
                        })
                        .sum::<usize>()
                })
                .sum()
        };
        assert!(gaps(Method::Spread) > gaps(Method::Scatter) * 12 / 10);
    }

    #[test]
    fn dangers_never_cover_the_ends_or_a_rock() {
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let mut p = place(Method::Scatter, 9, 14, &mut rng);
            let stops = explore_with(&p.board, 1).stops;
            let spots = crossed_cells(&p.board, &stops);
            let added = add_dangers(&mut p.board, spots, 3, 2, &mut rng);
            assert_eq!(p.board.tile(p.board.start), Tile::Ice);
            assert_eq!(p.board.tile(p.board.goal), Tile::Ice);
            assert_eq!(p.board.count(Tile::Rock), p.order.len());
            assert!(added.len() <= 5);
            for (i, &cell) in added.iter().enumerate() {
                let want = if i < 3 { Tile::Spikes } else { Tile::Hole };
                assert_eq!(p.board.tile(cell), want);
            }
        }
    }

    #[test]
    fn method_numbers_round_trip() {
        for m in Method::ALL {
            assert_eq!(Method::from_index(m.index()), Some(m));
        }
        assert_eq!(Method::from_index(5), None);
    }
}
