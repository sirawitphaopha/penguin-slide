//! กระดานน้ำแข็งกับกติกาการไถล

/// หัวใจตอนเริ่มด่าน
pub const HEARTS: u32 = 3;

/// ทิศที่กดได้
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// ขึ้น
    Up,
    /// ขวา
    Right,
    /// ลง
    Down,
    /// ซ้าย
    Left,
}

impl Dir {
    /// ทั้งสี่ทิศ เรียงตามเลขที่ส่งข้ามไปหน้าเว็บ
    pub const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    /// เลขประจำทิศ 0 ถึง 3
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Up => 0,
            Self::Right => 1,
            Self::Down => 2,
            Self::Left => 3,
        }
    }

    /// ทิศจากเลข
    #[must_use]
    pub fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }
}

/// ของที่อยู่ในช่อง
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// น้ำแข็งเปล่า ไถลผ่าน
    Ice,
    /// หิน ชนแล้วหยุด
    Rock,
    /// หนามน้ำแข็ง ไถลผ่านได้ เสียหัวใจหนึ่งดวง
    Spikes,
    /// หลุมน้ำแข็ง ผ่านแล้วตกน้ำ
    Hole,
}

impl Tile {
    /// เลขประจำชนิด
    #[must_use]
    pub fn index(self) -> u8 {
        match self {
            Self::Ice => 0,
            Self::Rock => 1,
            Self::Spikes => 2,
            Self::Hole => 3,
        }
    }
}

/// ผลของการไถลหนึ่งครั้ง
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    /// ช่องที่หยุด หรือช่องที่ตาย
    pub end: usize,
    /// หัวใจที่เหลือ
    pub hearts: u32,
    /// ตกน้ำ
    pub sunk: bool,
}

impl Run {
    /// ยังรอดอยู่
    #[must_use]
    pub fn alive(&self) -> bool {
        !self.sunk && self.hearts > 0
    }
}

/// กระดานสี่เหลี่ยมจัตุรัส ช่องนับจากซ้ายบน `ช่อง = แถว × ด้าน + คอลัมน์`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    side: usize,
    tiles: Vec<Tile>,
    /// ช่องที่เพนกวินเริ่ม
    pub start: usize,
    /// ช่องที่ปลาอยู่
    pub goal: usize,
}

impl Board {
    /// กระดานเปล่า มีแต่น้ำแข็ง
    #[must_use]
    pub fn empty(side: usize) -> Self {
        Self {
            side,
            tiles: vec![Tile::Ice; side * side],
            start: 0,
            goal: 0,
        }
    }

    /// จำนวนช่องต่อด้าน
    #[must_use]
    pub fn side(&self) -> usize {
        self.side
    }

    /// จำนวนช่องทั้งหมด
    #[must_use]
    pub fn cells(&self) -> usize {
        self.tiles.len()
    }

    /// ของในช่องนี้ · นอกกระดานนับเป็นหิน
    #[must_use]
    pub fn tile(&self, cell: usize) -> Tile {
        self.tiles.get(cell).copied().unwrap_or(Tile::Rock)
    }

    /// ช่องนี้มีหินไหม
    #[must_use]
    pub fn is_rock(&self, cell: usize) -> bool {
        self.tile(cell) == Tile::Rock
    }

    /// วางของลงช่องที่ยังว่าง คืน `true` เมื่อวางได้จริง
    pub fn put(&mut self, cell: usize, tile: Tile) -> bool {
        match self.tiles.get_mut(cell) {
            Some(spot) if *spot == Tile::Ice => {
                *spot = tile;
                true
            }
            _ => false,
        }
    }

    /// ทุกช่องเป็นเลขของ [`Tile::index`]
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        self.tiles.iter().map(|t| t.index()).collect()
    }

    /// จำนวนช่องที่เป็นของชนิดนี้
    #[must_use]
    pub fn count(&self, tile: Tile) -> usize {
        self.tiles.iter().filter(|&&t| t == tile).count()
    }

    /// ช่องข้าง ๆ ในทิศนั้น · ชนขอบได้ `None`
    #[must_use]
    pub fn next(&self, cell: usize, dir: Dir) -> Option<usize> {
        if self.side == 0 || cell >= self.cells() {
            return None;
        }
        let (col, row) = (cell % self.side, cell / self.side);
        match dir {
            Dir::Up => (row > 0).then(|| cell - self.side),
            Dir::Right => (col + 1 < self.side).then(|| cell + 1),
            Dir::Down => (row + 1 < self.side).then(|| cell + self.side),
            Dir::Left => (col > 0).then(|| cell - 1),
        }
    }

    /// ไถลจากช่องหนึ่งไปทิศหนึ่งจนชนหินหรือขอบ
    ///
    /// ถึงปลาแล้วหยุดที่ปลา · ผ่านหนามเสียหัวใจ หมดแล้วหยุดตรงนั้น · เจอหลุมจมตรงนั้น
    #[must_use]
    pub fn slide(&self, from: usize, dir: Dir, hearts: u32) -> Run {
        let mut run = Run {
            end: from,
            hearts,
            sunk: false,
        };
        while let Some(next) = self.next(run.end, dir) {
            let tile = self.tile(next);
            if tile == Tile::Rock {
                break;
            }
            run.end = next;
            match tile {
                Tile::Spikes => run.hearts = run.hearts.saturating_sub(1),
                Tile::Hole => run.sunk = true,
                Tile::Ice | Tile::Rock => {}
            }
            if next == self.goal || !run.alive() {
                break;
            }
        }
        run
    }

    /// ระยะห่างระหว่างสองช่องแบบเดินตามแถวและคอลัมน์
    #[must_use]
    pub fn distance(&self, a: usize, b: usize) -> usize {
        let side = self.side.max(1);
        (a % side).abs_diff(b % side) + (a / side).abs_diff(b / side)
    }
}

/// อ่านกระดานจากภาพตัวอักษร ใช้ในข้อทดสอบ
/// `#` หิน `^` หนาม `O` หลุม `S` เริ่ม `E` ปลา `.` ว่าง
#[cfg(test)]
pub(crate) fn from_picture(rows: &[&str]) -> Board {
    let mut board = Board::empty(rows.len());
    for (cell, mark) in rows.iter().flat_map(|r| r.chars()).enumerate() {
        match mark {
            '#' => assert!(board.put(cell, Tile::Rock)),
            '^' => assert!(board.put(cell, Tile::Spikes)),
            'O' => assert!(board.put(cell, Tile::Hole)),
            'S' => board.start = cell,
            'E' => board.goal = cell,
            _ => {}
        }
    }
    board
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slides_until_a_rock_an_edge_or_the_fish() {
        let b = from_picture(&["S..#", "....", "E..#", "...."]);
        assert_eq!(b.slide(0, Dir::Right, 3).end, 2, "หยุดหน้าหิน");
        assert_eq!(b.slide(2, Dir::Down, 3).end, 14, "หยุดที่ขอบ");
        assert_eq!(b.slide(0, Dir::Down, 3).end, 8, "ผ่านปลาแล้วหยุดที่ปลา");
        assert_eq!(b.slide(0, Dir::Up, 3).end, 0, "ติดขอบอยู่ ไม่ขยับ");
    }

    #[test]
    fn spikes_cost_a_heart_each_and_stop_at_zero() {
        let b = from_picture(&["S^^.", "....", "....", "...E"]);
        let run = b.slide(0, Dir::Right, 3);
        assert_eq!((run.end, run.hearts, run.alive()), (3, 1, true));
        let run = b.slide(0, Dir::Right, 2);
        assert_eq!((run.end, run.hearts, run.alive()), (2, 0, false));
    }

    #[test]
    fn a_hole_ends_the_run_on_the_spot() {
        let b = from_picture(&["S.O.", "....", "....", "...E"]);
        let run = b.slide(0, Dir::Right, 3);
        assert_eq!((run.end, run.hearts, run.sunk), (2, 3, true));
    }

    #[test]
    fn does_not_wrap_around_rows() {
        let b = from_picture(&["...", "S..", "..E"]);
        assert_eq!(b.next(2, Dir::Right), None);
        assert_eq!(b.next(3, Dir::Left), None);
        assert_eq!(b.next(99, Dir::Left), None);
    }

    #[test]
    fn a_cell_holds_only_one_thing() {
        let mut b = Board::empty(3);
        assert!(b.put(4, Tile::Rock));
        assert!(!b.put(4, Tile::Hole));
        assert!(!b.put(9, Tile::Rock));
        assert_eq!(b.count(Tile::Rock), 1);
    }
}
