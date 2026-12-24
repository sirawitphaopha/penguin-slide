use super::*;
use crate::board::from_picture;
use crate::board::tests::{messy, slow_slide};
use std::collections::HashSet;

/// ด่านที่วาดให้ดูในแชทวันแรก เฉลย 5 ครั้ง ขึ้น ขวา ลง ขวา ลง
const FIRST: [&str; 7] = [
    "....#..", ".......", ".......", "...#..E", "....#..", "...#..#", "S.##...",
];

fn cells(path: &[(usize, u32)]) -> Vec<usize> {
    path.iter().map(|p| p.0).collect()
}

#[test]
fn finds_the_known_answer() {
    let b = from_picture(&FIRST);
    let r = explore(&b);
    assert_eq!(r.to_goal(b.start, HEARTS), Some(5));
    assert_eq!(cells(&best_path(&b, &r)), vec![42, 0, 3, 17, 20, 27]);
    assert_eq!((r.drownings, r.stings), (0, 0));
}

#[test]
fn a_hole_on_the_way_forces_another_route() {
    let mut rows = FIRST;
    rows[1] = "...O...";
    let b = from_picture(&rows);
    let r = explore(&b);
    assert!(r.drownings > 0);
    let path = best_path(&b, &r);
    assert_ne!(cells(&path), vec![42, 0, 3, 17, 20, 27]);
    assert!(path.is_empty() || path.last().map(|p| p.0) == Some(b.goal));
}

#[test]
fn spikes_may_be_a_shortcut_and_the_path_says_what_it_cost() {
    let b = from_picture(&["S^^E", "....", "....", "...."]);
    let r = explore(&b);
    assert_eq!(best_path(&b, &r), vec![(0, 3), (3, 1)]);
    let b = from_picture(&["S^^^E", ".....", ".....", ".....", "....."]);
    let r = explore(&b);
    assert!(
        r.to_goal(b.start, HEARTS).is_some_and(|n| n > 1),
        "ตรงไปตายพอดี"
    );
}

#[test]
fn depth_never_goes_down() {
    let r = explore(&from_picture(&FIRST));
    assert!(r.stops.windows(2).all(|w| w[0].depth <= w[1].depth));
}

#[test]
fn an_unreachable_fish_has_no_answer() {
    let b = from_picture(&["S...", "....", ".E..", "...."]);
    let r = explore(&b);
    assert_eq!(r.to_goal(b.start, HEARTS), None);
    assert!(best_path(&b, &r).is_empty());
    assert_eq!(best_dir(&b, &r, b.start, HEARTS), None);
    assert_eq!(r.traps, r.stops.len());
    assert_eq!(r.to_goal(b.start, 0), None);
    assert_eq!(r.to_goal(b.start, 9), None);
}

/// หาจำนวนครั้งที่น้อยที่สุดด้วยการลองทุกทางไปข้างหน้า ไม่ใช้โค้ดของตัวหาเฉลย
fn slow_answer(b: &Board, cell: usize, hearts: u32) -> Option<u32> {
    let mut seen = HashSet::from([(cell, hearts)]);
    let mut ring = vec![(cell, hearts)];
    for presses in 0.. {
        if ring.iter().any(|s| s.0 == b.goal) {
            return Some(presses);
        }
        let mut wider = Vec::new();
        for (at, left) in ring {
            for dir in Dir::ALL {
                let (end, now, sunk) = slow_slide(b, at, dir, left);
                if end != at && !sunk && now > 0 && seen.insert((end, now)) {
                    wider.push((end, now));
                }
            }
        }
        if wider.is_empty() {
            return None;
        }
        ring = wider;
    }
    None
}

#[test]
fn the_solver_agrees_with_trying_every_way() {
    let mut solved = 0;
    for seed in 0..300 {
        let b = messy(seed, 5 + seed as usize % 5);
        let r = explore(&b);
        let (mut traps, mut drownings, mut stings) = (0, 0, 0);
        for s in &r.stops {
            let want = slow_answer(&b, s.cell, s.hearts);
            assert_eq!(r.to_goal(s.cell, s.hearts), want, "{seed} {s:?}");
            traps += usize::from(want.is_none());
            if s.cell == b.goal {
                continue;
            }
            for dir in Dir::ALL {
                let (_, left, sunk) = slow_slide(&b, s.cell, dir, s.hearts);
                drownings += usize::from(sunk);
                stings += usize::from(left < s.hearts);
            }
        }
        assert_eq!(
            (r.traps, r.drownings, r.stings),
            (traps, drownings, stings),
            "{seed}"
        );
        solved += usize::from(r.to_goal(b.start, HEARTS).is_some());
    }
    assert!(
        (50..290).contains(&solved),
        "กระดานทดสอบต้องมีทั้งแบบไปถึงและไม่ถึง ได้ {solved}"
    );
}

#[test]
fn the_shown_path_can_really_be_walked() {
    for seed in 0..300 {
        let b = messy(seed, 7);
        let r = explore(&b);
        let path = best_path(&b, &r);
        let Some(best) = r.to_goal(b.start, HEARTS) else {
            assert!(path.is_empty());
            continue;
        };
        assert_eq!(path.len() as u32, best + 1, "{seed}");
        assert_eq!(path.last().unwrap().0, b.goal);
        for step in path.windows(2) {
            let reached = Dir::ALL
                .iter()
                .any(|&d| slow_slide(&b, step[0].0, d, step[0].1) == (step[1].0, step[1].1, false));
            assert!(reached, "{seed} จาก {:?} ไป {:?}", step[0], step[1]);
        }
    }
}

#[test]
fn equal_ways_prefer_the_one_that_keeps_more_hearts() {
    // ลงแล้วขวา กับ ขวาแล้วลง สองครั้งเท่ากัน แต่ทางขวาโดนหนาม
    let b = from_picture(&["S^.", "...", "..E"]);
    let r = explore(&b);
    assert_eq!(best_dir(&b, &r, 0, 3), Some(Dir::Down));
    assert_eq!(best_path(&b, &r), vec![(0, 3), (6, 3), (8, 3)]);
}

#[test]
fn every_stop_knows_where_it_came_from() {
    for seed in 0..80 {
        let b = messy(seed, 9);
        let r = explore(&b);
        for s in r.stops.iter().skip(1) {
            let parent = r
                .stops
                .iter()
                .any(|p| p.cell == s.from && p.depth + 1 == s.depth && p.hearts >= s.hearts);
            assert!(parent, "{seed} {s:?}");
        }
    }
}

#[test]
fn decoys_weigh_death_twice() {
    // จากเริ่ม ขวาไปหาปลา ลงไปตกหลุม นอกนั้นติดขอบ
    let b = from_picture(&["S.E", "O..", "..."]);
    let r = explore(&b);
    let path = best_path(&b, &r);
    assert_eq!(decoys(&b, &r, &path), 2);
    // ลงไปหยุดมุมล่างแทน รอดแต่ไม่ใกล้ปลาขึ้น นับหนึ่ง
    let b = from_picture(&["S.E", "...", "..."]);
    let r = explore(&b);
    assert_eq!(decoys(&b, &r, &best_path(&b, &r)), 1);
}

#[test]
fn one_heart_is_enough_when_there_are_only_rocks() {
    let b = from_picture(&FIRST);
    let (full, bare) = (explore(&b), explore_with(&b, 1));
    assert_eq!(full.stops.len(), bare.stops.len());
    assert_eq!(full.to_goal(b.start, 3), bare.to_goal(b.start, 1));
    // หัวใจนอกช่วงถูกบีบเข้ามา ไม่ล้ม
    assert_eq!(explore_with(&b, 0).stops[0].hearts, 1);
    assert_eq!(explore_with(&b, 99).stops[0].hearts, HEARTS);
}
