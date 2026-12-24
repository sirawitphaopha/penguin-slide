use super::*;
use crate::code::MapCode;
use crate::level::{Density, Level, make};

fn start(seed: u32) -> Play {
    let code = MapCode {
        level: Level::Medium,
        method: None,
        density: Density::Any,
        seed,
    };
    Play::new(make(code).unwrap().chosen)
}

fn finish(p: &mut Play) {
    while let Some(dir) = p.hint() {
        assert!(matches!(p.press(dir), Press::Slid(run) if run.alive()));
    }
}

#[test]
fn following_every_hint_scores_full() {
    for seed in 0..40 {
        let mut p = start(seed);
        finish(&mut p);
        assert!(p.won());
        assert_eq!(p.score(), 100);
        assert_eq!(p.hints(), p.level().best());
        assert_eq!(p.press(Dir::Up), Press::Over);
        assert!(!p.undo(), "จบแล้วย้อนไม่ได้");
    }
}

#[test]
fn dying_stops_the_game_and_undo_brings_the_hearts_back() {
    // เดินตามใบ้ไปเรื่อย ๆ จนถึงจุดที่มีทิศให้ตาย แล้วลองตายดู
    let mut died = 0;
    for seed in 0..40 {
        let mut p = start(seed);
        while let Some(good) = p.hint() {
            let before = p.now();
            let board = p.level().board.clone();
            let bad = Dir::ALL
                .into_iter()
                .find(|&d| !board.slide(before.end, d, before.hearts).alive());
            if let Some(bad) = bad {
                p.press(bad);
                assert!(!p.now().alive() && !p.won());
                assert_eq!(p.press(good), Press::Over);
                assert_eq!(p.hint(), None);
                assert!(p.undo());
                assert_eq!(p.now(), before);
                died += 1;
            }
            p.press(good);
        }
    }
    assert!(died > 20);
}

#[test]
fn a_blocked_press_is_free_and_a_repeated_hint_counts_once() {
    let mut p = start(3);
    p.hint();
    p.hint();
    assert_eq!(p.hints(), 1);
    let (board, now) = (p.level().board.clone(), p.now());
    for dir in Dir::ALL {
        if board.slide(now.end, dir, now.hearts).end == now.end {
            assert_eq!(p.press(dir), Press::Blocked);
        }
    }
    assert_eq!(p.presses(), 0);
}

#[test]
fn restart_clears_everything() {
    let mut p = start(5);
    finish(&mut p);
    p.restart();
    assert_eq!((p.presses(), p.hints(), p.score()), (0, 0, 0));
    assert_eq!(p.now().hearts, HEARTS);
    assert!(!p.can_undo());
}

#[test]
fn any_mash_of_keys_keeps_the_book_straight() {
    let mut rng = crate::rng::Rng::new(12);
    let mut endings = [0; 3];
    for seed in 0..60 {
        let mut p = start(seed);
        let mut past = vec![p.now()];
        let mut presses = 0;
        for _ in 0..120 {
            let before = p.now();
            if rng.below(5) == 0 {
                let could = p.can_undo();
                assert_eq!(p.undo(), could);
                if could {
                    past.pop();
                }
            } else {
                match p.press(Dir::ALL[rng.below(4)]) {
                    Press::Slid(run) => {
                        assert_eq!(run, p.now());
                        assert!(run.hearts <= before.hearts);
                        past.push(run);
                        presses += 1;
                    }
                    Press::Blocked => assert_eq!(p.now(), before),
                    Press::Over => assert!(p.won() || !p.now().alive()),
                }
            }
            assert_eq!(Some(&p.now()), past.last(), "ย้อนแล้วต้องได้จุดก่อนหน้าเป๊ะ");
            assert_eq!(p.presses(), presses, "ย้อนแล้วครั้งที่กดยังนับอยู่");
            assert_eq!(p.can_undo(), past.len() > 1 && !p.won());
            assert!(p.score() <= 100);
            assert_eq!(p.score() > 0, p.won());
        }
        endings[0] += usize::from(p.won());
        endings[1] += usize::from(p.now().sunk);
        endings[2] += usize::from(p.now().hearts == 0);
    }
    assert!(endings[0] > 0 && endings[1] > 0, "{endings:?}");
}

#[test]
fn each_good_press_brings_the_fish_one_closer() {
    for seed in 0..40 {
        let mut p = start(seed);
        let mut left = p.left().unwrap();
        assert_eq!(left, p.level().best());
        while let Some(dir) = p.hint() {
            p.press(dir);
            left -= 1;
            assert_eq!(p.left(), Some(left));
        }
        assert_eq!(left, 0);
    }
}

#[test]
fn wasted_presses_lower_the_score() {
    let mut p = start(2);
    let first = p.hint().unwrap();
    p.press(first);
    assert!(p.undo());
    finish(&mut p);
    let best = p.level().best();
    assert_eq!(p.presses(), best + 1);
    assert_eq!(p.score(), best * 100 / (best + 1));
}

#[test]
fn running_out_of_hearts_is_death_without_water() {
    // รหัสที่หนามอยู่บนทางวนกลับ ซ้าย ขึ้น ขวา ซ้าย ขวา
    let level = make(MapCode::read("0000-0012").unwrap()).unwrap().chosen;
    let mut p = Play::new(level);
    for dir in [Dir::Left, Dir::Up, Dir::Right, Dir::Left, Dir::Right] {
        assert!(matches!(p.press(dir), Press::Slid(_)));
    }
    let now = p.now();
    assert_eq!((now.hearts, now.sunk, now.alive()), (0, false, false));
    assert_eq!((p.left(), p.score(), p.hint()), (None, 0, None));
    assert!(p.undo() && p.now().hearts == 1);
}
