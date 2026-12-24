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

#[test]
fn cluster_piles_rocks_closer_than_scatter() {
    let touching = |m| -> usize {
        (0..200)
            .map(|s| {
                let p = place(m, 11, 18, &mut Rng::new(s));
                p.order
                    .iter()
                    .filter(|&&a| p.order.iter().any(|&b| p.board.distance(a, b) == 1))
                    .count()
            })
            .sum()
    };
    assert!(touching(Method::Cluster) > touching(Method::Scatter) * 13 / 10);
    assert!(touching(Method::Spread) < touching(Method::Scatter));
}

#[test]
fn trail_nearly_always_leaves_a_way_to_the_fish() {
    let reached = |m| {
        (0..300)
            .filter(|&s| {
                let b = place(m, 9, 14, &mut Rng::new(s)).board;
                explore_with(&b, 1).to_goal(b.start, 1).is_some()
            })
            .count()
    };
    let (trail, scatter) = (reached(Method::Trail), reached(Method::Scatter));
    assert!(trail > 285, "ทางเดินที่ลองไว้ต้องเดินได้จริง ได้ {trail} จาก 300");
    assert!(trail > scatter);
}

#[test]
fn placing_ends_even_when_the_board_is_nearly_full() {
    for method in Method::ALL {
        for (side, rocks) in [(3, 7), (3, 9), (5, 40), (7, 0)] {
            let p = place(method, side, rocks, &mut Rng::new(1));
            assert_eq!(p.board.count(Tile::Rock), p.order.len(), "{method:?}");
            assert!(p.board.start < p.board.cells(), "{method:?} {side} {rocks}");
        }
    }
}

#[test]
fn start_and_fish_are_never_the_same_cell() {
    for method in [
        Method::Scatter,
        Method::Spread,
        Method::Cluster,
        Method::Mirror,
    ] {
        for seed in 0..500 {
            let b = place(method, 7, 9, &mut Rng::new(seed)).board;
            assert_ne!(b.start, b.goal, "{method:?} {seed}");
        }
    }
}

#[test]
fn crossed_cells_are_exactly_the_ones_the_penguin_passes() {
    // จากมุมซ้ายบน ไปได้แค่รอบขอบ ช่องกลางไม่มีใครผ่าน
    let b = crate::board::from_picture(&["S..", "...", "E.."]);
    let stops = explore_with(&b, 1).stops;
    assert_eq!(crossed_cells(&b, &stops), [1, 2, 3, 5, 7, 8]);
}

#[test]
fn dangers_stop_when_the_spots_run_out() {
    let mut b = Board::empty(5);
    let mut rng = Rng::new(4);
    assert!(add_dangers(&mut b, Vec::new(), 3, 2, &mut rng).is_empty());
    let added = add_dangers(&mut b, vec![7, 9], 1, 5, &mut rng);
    assert_eq!(added.len(), 2);
    assert_eq!((b.count(Tile::Spikes), b.count(Tile::Hole)), (1, 1));
}
