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

#[test]
fn the_recipe_in_the_code_is_what_you_get() {
    for level in Level::ALL {
        let rules = level.rules();
        for method in Method::ALL {
            for density in Density::ALL {
                let recipe = MapCode {
                    level,
                    method: Some(method),
                    density,
                    seed: 11,
                };
                let Some(made) = make(recipe) else { continue };
                assert_eq!((made.method, made.code), (method, recipe));
                let (low, high) = density.range(rules.rocks);
                let extra = usize::from(method == Method::Mirror);
                let all = made.runners_up.iter().chain([&made.chosen]);
                for c in all {
                    let b = &c.board;
                    let rocks = b.count(Tile::Rock);
                    assert_eq!(b.side(), rules.side);
                    assert!(
                        (low..=high + extra).contains(&rocks),
                        "{recipe:?} หิน {rocks}"
                    );
                    let (spikes, holes) = (b.count(Tile::Spikes), b.count(Tile::Hole));
                    assert!((rules.spikes.0..=rules.spikes.1).contains(&spikes));
                    assert!((rules.holes.0..=rules.holes.1).contains(&holes));
                    assert_eq!(c.dangers.len(), spikes + holes);
                }
            }
        }
    }
}

#[test]
fn different_seeds_give_different_maps() {
    for level in Level::ALL {
        let maps: std::collections::HashSet<Vec<u32>> = (0..60)
            .map(|s| make(code(level, None, s)).unwrap().chosen.pack())
            .collect();
        assert!(maps.len() >= 59, "{level:?} ซ้ำกันจนเหลือ {}", maps.len());
    }
}

#[test]
fn thrown_samples_really_break_the_rule_they_are_shown_for() {
    let mut seen = [0; 5];
    for level in [Level::Easy, Level::Medium, Level::Hard] {
        let rules = level.rules();
        for seed in 0..40 {
            let made = make(code(level, None, seed)).unwrap();
            for (board, why) in &made.thrown {
                seen[usize::from(why.index())] += 1;
                let r = explore(board);
                let best = r.to_goal(board.start, HEARTS);
                match why {
                    Reject::NoWay => assert_eq!(best, None),
                    Reject::TooShort => assert!(best.unwrap() < rules.answer.0),
                    Reject::TooLong => assert!(best.unwrap() > rules.answer.1),
                    Reject::Trap => assert!(r.traps > 0),
                    Reject::Tame => assert!(r.drownings == 0 || r.stings == 0),
                }
            }
            for why in Reject::ALL {
                let shown = made.thrown.iter().filter(|t| t.1 == why).count();
                let counted = made.rejected[usize::from(why.index())];
                assert_eq!(shown, (counted as usize).min(SAMPLES));
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 0), "ต้องได้ลองครบทุกเหตุผล {seen:?}");
}

#[test]
fn numbers_of_every_choice_round_trip() {
    for l in Level::ALL {
        assert_eq!(Level::from_index(l.index()), Some(l));
    }
    for d in Density::ALL {
        assert_eq!(Density::from_index(d.index()), Some(d));
    }
    for (i, r) in Reject::ALL.into_iter().enumerate() {
        assert_eq!(usize::from(r.index()), i);
    }
    assert_eq!((Level::from_index(4), Density::from_index(4)), (None, None));
}

#[test]
fn levels_only_get_harder() {
    let rules = Level::ALL.map(Level::rules);
    for pair in rules.windows(2) {
        let (easy, hard) = (pair[0], pair[1]);
        assert!(easy.side < hard.side);
        assert!(easy.answer.1 < hard.answer.0, "ช่วงเฉลยห้ามเหลื่อมกัน");
        assert!(easy.rocks.0 < hard.rocks.0 && easy.rocks.1 < hard.rocks.1);
    }
}

#[test]
fn a_half_saved_map_is_refused() {
    let whole = make(code(Level::Medium, None, 3)).unwrap().chosen.pack();
    let rocks = whole[3] as usize;
    let spikes = whole[4] as usize;
    // ข้อมูลขาดกลางทาง เดิมเปิดเป็นอีกแมพหนึ่งที่หินหายไปเงียบ ๆ
    for keep in 0..5 + rocks + spikes {
        assert!(
            Candidate::unpack(&whole[..keep]).is_none(),
            "เหลือ {keep} ตัว"
        );
    }
    assert!(Candidate::unpack(&whole).is_some());
    // บอกว่ามีหินสามก้อนแต่ส่งมาก้อนเดียว
    assert!(Candidate::unpack(&[7, 0, 6, 3, 0, 20]).is_none());
    assert!(Candidate::unpack(&[7, 0, 6, 1, 0, 20]).is_some());
}

#[test]
fn a_map_that_starts_on_the_fish_is_refused() {
    assert!(Candidate::unpack(&[7, 3, 3, 0, 0]).is_none());
}

#[test]
fn broken_numbers_never_crash() {
    let whole = make(code(Level::Easy, None, 1)).unwrap().chosen.pack();
    let mut rng = Rng::new(5);
    for _ in 0..5_000 {
        let mut bad = whole.clone();
        for _ in 0..=rng.below(3) {
            let at = rng.below(bad.len());
            bad[at] = [0, 1, 48, 49, 999, u32::MAX][rng.below(6)];
        }
        if let Some(c) = Candidate::unpack(&bad) {
            assert!(c.best() > 0);
            assert_eq!(c.path.last().map(|p| p.0), Some(c.board.goal));
        }
    }
}

#[test]
fn charm_is_the_formula_the_lab_page_tells() {
    // หน้าเบื้องหลังเขียนว่า จำนวนทางลวงคูณสิบ บวกจำนวนจุดหยุด
    for seed in 0..20 {
        let c = make(code(Level::Easy, None, seed)).unwrap().chosen;
        assert_eq!(c.charm(), c.decoys * 10 + c.report.stops.len() as u32);
    }
}
