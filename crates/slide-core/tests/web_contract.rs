//! ของที่เขียนไว้ทั้งฝั่ง Rust และฝั่งเว็บต้องตรงกัน ตัวคอมไพล์เห็นทีละฝั่งจึงจับไม่ได้

use slide_core::level::Level;
use slide_core::model::Part;
use slide_core::sound::Cue;

const SOUND: &str = include_str!("../../../web/src/lib/sound.ts");
const MODELS: &str = include_str!("../../../web/src/scene/models.ts");
const WORDS: &str = include_str!("../../../web/src/lib/words.ts");
const BOARD: &str = include_str!("../../../web/src/lib/board.ts");
const DOCK: &str = include_str!("../../../web/src/hud/Dock.tsx");

/// ข้อความหลัง `from` จนถึง `to`
fn slice<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    text.split_once(from)
        .and_then(|(_, rest)| rest.split_once(to))
        .map_or("", |(inside, _)| inside)
}

/// ชื่อในเครื่องหมายคำพูดตามลำดับ
fn names(list: &str) -> Vec<String> {
    list.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

fn numbers(list: &str) -> Vec<usize> {
    list.split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect()
}

#[test]
fn cue_names_on_the_web_match_the_rust_order() {
    let web = names(slice(SOUND, "const CUES = [", "]"));
    let rust: Vec<String> = Cue::ALL
        .iter()
        .map(|c| format!("{c:?}").to_lowercase())
        .collect();
    assert_eq!(web, rust, "สลับแล้วกดปุ่มหนึ่งจะได้ยินเสียงของอีกปุ่ม");
}

#[test]
fn model_numbers_on_the_web_match_the_rust_order() {
    let ones = names(slice(MODELS, "const ONE = [", "]"));
    for (i, name) in ones.iter().enumerate() {
        let part = format!("{:?}", Part::ALL[i]);
        assert!(part.eq_ignore_ascii_case(name), "{i} {name} คือ {part}");
    }
    let many = slice(MODELS, "const MANY = {", "}");
    for (name, part, tested) in [
        ("rock", Part::Rock, 6),
        ("pine", Part::Pine, 3),
        ("spikes", Part::Spikes, 3),
        ("rim", Part::Rim, 3),
    ] {
        let pair = numbers(slice(many, &format!("{name}: ["), "]"));
        assert_eq!(Part::ALL.get(pair[0]), Some(&part), "{name}");
        // เว็บขอเกินจำนวนแบบที่เทสตรวจแล้ว อาจได้แบบที่มีเศษลอย
        assert!((1..=tested).contains(&pair[1]), "{name}");
    }
    let mound = numbers(slice(MODELS, "const MOUND = ", ";"));
    assert_eq!(Part::ALL.get(mound[0]), Some(&Part::Mound));
    assert_eq!(ones.len() + 5, Part::ALL.len(), "มีชิ้นที่ปั้นแล้วไม่ได้ใช้");
}

#[test]
fn board_facts_on_the_web_match_the_rules() {
    let sides = numbers(slice(WORDS, "SIDES = [", "]"));
    assert_eq!(sides, Level::ALL.map(|l| l.rules().side));
    let tiles = slice(BOARD, "const TILE = {", "}");
    assert_eq!(tiles.trim(), "ice: 0, rock: 1, spikes: 2, hole: 3");
    let hearts = numbers(slice(DOCK, "const HEARTS = ", ";"));
    assert_eq!(hearts, [slide_core::board::HEARTS as usize]);
}

#[test]
fn every_place_that_says_the_version_agrees() {
    let now = env!("CARGO_PKG_VERSION");
    let package = include_str!("../../../web/package.json");
    assert_eq!(slice(package, "\"version\": \"", "\""), now, "package.json");
    let lock = include_str!("../../../web/package-lock.json");
    assert_eq!(
        slice(lock, "\"version\": \"", "\""),
        now,
        "package-lock.json"
    );
    let guide = include_str!("../../../CLAUDE.md");
    assert_eq!(slice(guide, "รุ่น ", " "), now, "CLAUDE.md");
    for readme in [
        include_str!("../../../README.md"),
        include_str!("../../../README.en.md"),
    ] {
        assert_eq!(slice(readme, "badge/version-", "-"), now, "README");
    }
}
