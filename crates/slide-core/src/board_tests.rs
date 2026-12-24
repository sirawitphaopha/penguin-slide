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

#[test]
fn numbers_sent_to_the_web_round_trip() {
    for (i, dir) in Dir::ALL.into_iter().enumerate() {
        assert_eq!(usize::from(dir.index()), i);
        assert_eq!(Dir::from_index(dir.index()), Some(dir));
    }
    assert_eq!(Dir::from_index(4), None);
    assert_eq!(Dir::from_index(255), None);
    let b = from_picture(&["S#^", "O..", "..E"]);
    assert_eq!(b.bytes(), [0, 1, 2, 3, 0, 0, 0, 0, 0]);
    assert_eq!(b.count(Tile::Ice), 6);
}

#[test]
fn every_direction_moves_the_way_its_name_says() {
    let b = Board::empty(5);
    // ช่อง 12 อยู่กลางกระดาน
    assert_eq!(b.next(12, Dir::Up), Some(7));
    assert_eq!(b.next(12, Dir::Right), Some(13));
    assert_eq!(b.next(12, Dir::Down), Some(17));
    assert_eq!(b.next(12, Dir::Left), Some(11));
    for dir in Dir::ALL {
        let corner = [0, 4, 24, 20].map(|c| b.next(c, dir).is_none());
        assert_eq!(corner.iter().filter(|&&stuck| stuck).count(), 2, "{dir:?}");
    }
}

#[test]
fn outside_the_board_is_solid() {
    let b = Board::empty(4);
    assert_eq!(b.tile(16), Tile::Rock);
    assert!(b.is_rock(usize::MAX));
    let none = Board::empty(0);
    assert_eq!(none.next(0, Dir::Up), None);
    assert_eq!(none.slide(0, Dir::Up, 3).end, 0);
}

#[test]
fn the_fish_saves_a_penguin_that_would_slide_into_a_hole() {
    let b = from_picture(&["S.EO", "....", "....", "...."]);
    let run = b.slide(0, Dir::Right, 1);
    assert_eq!((run.end, run.alive()), (2, true));
}

#[test]
fn distance_counts_steps_both_ways() {
    let b = Board::empty(7);
    assert_eq!(b.distance(0, 48), 12);
    assert_eq!(b.distance(48, 0), 12);
    assert_eq!(b.distance(6, 7), 7, "ท้ายแถวกับต้นแถวถัดไปไม่ได้อยู่ติดกัน");
    assert_eq!(b.distance(9, 9), 0);
}

/// กติกาเดียวกันที่เขียนอีกแบบ เดินทีละก้าวบนพิกัดแถวกับคอลัมน์ ไม่ใช้โค้ดของเกม
pub(crate) fn slow_slide(b: &Board, from: usize, dir: Dir, hearts: u32) -> (usize, u32, bool) {
    let side = b.side() as i32;
    let bytes = b.bytes();
    let (dc, dr) = [(0, -1), (1, 0), (0, 1), (-1, 0)][usize::from(dir.index())];
    let (mut c, mut r) = (from as i32 % side, from as i32 / side);
    let mut left = hearts;
    loop {
        let (nc, nr) = (c + dc, r + dr);
        let here = (r * side + c) as usize;
        if nc < 0 || nr < 0 || nc >= side || nr >= side {
            return (here, left, false);
        }
        let to = (nr * side + nc) as usize;
        match bytes[to] {
            1 => return (here, left, false),
            3 => return (to, left, true),
            2 => left -= 1,
            _ => {}
        }
        if to == b.goal || left == 0 {
            return (to, left, false);
        }
        (c, r) = (nc, nr);
    }
}

/// กระดานมั่ว ๆ ที่มีของครบทุกชนิด
pub(crate) fn messy(seed: u64, side: usize) -> Board {
    let mut rng = crate::rng::Rng::new(seed);
    let mut b = Board::empty(side);
    b.start = rng.below(side * side);
    b.goal = (b.start + 1 + rng.below(side * side - 1)) % (side * side);
    for _ in 0..side * 3 {
        let cell = rng.below(side * side);
        let tile = [Tile::Rock, Tile::Rock, Tile::Spikes, Tile::Hole][rng.below(4)];
        if cell != b.start && cell != b.goal {
            b.put(cell, tile);
        }
    }
    b
}

#[test]
fn sliding_agrees_with_a_second_opinion_everywhere() {
    for seed in 0..400 {
        let b = messy(seed, 5 + seed as usize % 9);
        for cell in (0..b.cells()).filter(|&c| !b.is_rock(c)) {
            for dir in Dir::ALL {
                for hearts in 1..=HEARTS {
                    let run = b.slide(cell, dir, hearts);
                    let want = slow_slide(&b, cell, dir, hearts);
                    assert_eq!(
                        (run.end, run.hearts, run.sunk),
                        want,
                        "{seed} {cell} {dir:?}"
                    );
                }
            }
        }
    }
}
