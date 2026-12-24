use super::*;
use crate::rng::Rng;

fn some_codes() -> Vec<MapCode> {
    let mut rng = Rng::new(3);
    let mut out = Vec::new();
    for level in Level::ALL {
        for density in Density::ALL {
            for method in std::iter::once(None).chain(Method::ALL.map(Some)) {
                out.push(MapCode {
                    level,
                    method,
                    density,
                    seed: rng.below(1 << SEED_BITS) as u32,
                });
            }
        }
    }
    out
}

#[test]
fn reads_back_what_it_wrote() {
    for code in some_codes() {
        let text = code.text();
        assert_eq!(text.len(), 9, "{text}");
        assert_eq!(MapCode::read(&text), Ok(code), "{text}");
        let sloppy = format!(" {} ", text.to_lowercase().replace('-', " "));
        assert_eq!(MapCode::read(&sloppy), Ok(code), "{sloppy}");
    }
}

#[test]
fn one_wrong_letter_is_always_caught() {
    for code in some_codes() {
        let text = code.text().replace('-', "");
        for place in 0..8 {
            for &other in ALPHABET {
                let mut letters = text.clone().into_bytes();
                // 0 กับตัวสุดท้ายของชุดห่างกัน 31 พอดี ตัวตรวจแยกคู่นี้ไม่ออก
                let (was, now) = (letters[place], other);
                if was == now || [was, now].iter().all(|c| b"0Z".contains(c)) {
                    continue;
                }
                letters[place] = other;
                let wrong = String::from_utf8(letters).unwrap();
                assert!(MapCode::read(&wrong).is_err(), "{text} → {wrong}");
            }
        }
    }
}

#[test]
fn reads_a_code_typed_with_the_thai_keyboard_on() {
    // 01TP-2R0C และ 3 กับ 2 ที่แป้นไทยเป็นเครื่องหมาย
    let want = MapCode::read("01TP-2R0C");
    assert!(want.is_ok());
    assert_eq!(MapCode::read("จๅะยข/พจแ"), want);
    assert_eq!(MapCode::read("จๅะย/พจแ"), want);
    assert_eq!(digit_of('3'), Some(3));
}

#[test]
fn says_what_is_wrong() {
    assert_eq!(MapCode::read(""), Err(CodeError::Length));
    assert_eq!(MapCode::read("ABC"), Err(CodeError::Length));
    assert_eq!(MapCode::read("0000-00000"), Err(CodeError::Length));
    assert_eq!(MapCode::read("0000-00U0"), Err(CodeError::Letter));
    assert_eq!(MapCode::read("🐧🐧🐧🐧🐧🐧🐧🐧"), Err(CodeError::Letter));
}

/// แป้นเกษมณีไล่ตามแถวของแป้นพิมพ์จริง เขียนแยกจากตารางในโค้ดเพื่อตรวจกัน
const KEYS: &str = "1234567890-QWERTYUIOPASDFGHJKLZXCVBNM";
const PLAIN: &str = "ๅ/-ภถุึคตจขๆไำพะัีรนยฟหกดเ้่าสผปแอิืท";

fn on_thai_keyboard(text: &str) -> String {
    text.chars()
        .map(|c| {
            let at = KEYS.chars().position(|k| k == c).unwrap();
            PLAIN.chars().nth(at).unwrap()
        })
        .collect()
}

#[test]
fn every_code_can_be_typed_with_the_thai_keyboard_on() {
    let mut used = std::collections::HashSet::new();
    let mut rng = Rng::new(8);
    for i in 0..400 {
        let code = MapCode {
            level: Level::ALL[i % 4],
            method: None,
            density: Density::Any,
            seed: rng.below(1 << SEED_BITS) as u32,
        };
        let text = code.text();
        used.extend(text.chars());
        let thai = on_thai_keyboard(&text);
        assert_eq!(MapCode::read(&thai), Ok(code), "{text} พิมพ์เป็น {thai}");
    }
    assert_eq!(used.len(), 33, "ต้องได้ลองครบทุกตัวที่ใช้ในรหัสกับขีด");
}

#[test]
fn letters_that_look_alike_are_the_same() {
    let want = MapCode::read("0000-0012");
    assert!(want.is_ok());
    for text in ["OOOO-OOI2", "oooo-ool2", "0o0O 0OL2", "๐๐๐๐๐๐๑๒"] {
        assert_eq!(MapCode::read(text), want, "{text}");
    }
}

#[test]
fn a_dash_from_the_number_pad_is_still_a_dash() {
    // แป้นไทยปุ่ม 3 ได้ขีด แต่ขีดบนแป้นตัวเลขกับตอนสลับแป้นกลางทางคือขีดคั่นจริง
    let want = MapCode::read("01TP-2R0C");
    for text in ["จๅธญ-/ฑจฉ", "จๅะย-2R0C", "๐๑TP-๒R๐C"] {
        assert_eq!(MapCode::read(text), want, "{text}");
    }
}

#[test]
fn swapping_two_neighbours_is_caught() {
    for code in some_codes() {
        let text = code.text().replace('-', "");
        for place in 0..6 {
            let mut letters = text.clone().into_bytes();
            letters.swap(place, place + 1);
            let wrong = String::from_utf8(letters).unwrap();
            let same_digit = |c: u8| if c == b'Z' { b'0' } else { c };
            let (a, b) = (text.as_bytes()[place], text.as_bytes()[place + 1]);
            if same_digit(a) != same_digit(b) {
                assert!(MapCode::read(&wrong).is_err(), "{text} → {wrong}");
            }
        }
    }
}

/// เขียนรหัสจากบิตตรง ๆ พร้อมตัวตรวจที่ถูก ใช้ทำรหัสของรุ่นอื่น
fn raw(body: u64) -> String {
    let all = (body << 5) | checksum(body);
    (0..8)
        .rev()
        .map(|p| char::from(ALPHABET[((all >> (5 * p)) & 31) as usize]))
        .collect()
}

#[test]
fn a_code_from_another_version_says_unknown() {
    for other in 1..4_u64 {
        assert_eq!(MapCode::read(&raw(other << 33)), Err(CodeError::Unknown));
    }
    for method in [6_u64, 7] {
        assert_eq!(MapCode::read(&raw(method << 28)), Err(CodeError::Unknown));
    }
    assert!(MapCode::read(&raw(5 << 28)).is_ok());
}

#[test]
fn a_seed_too_big_is_cut_not_spilled_into_the_level() {
    let code = MapCode {
        level: Level::Easy,
        method: None,
        density: Density::Any,
        seed: u32::MAX,
    };
    let back = MapCode::read(&code.text()).unwrap();
    assert_eq!((back.level, back.density), (Level::Easy, Density::Any));
    assert_eq!(back.seed, (1 << SEED_BITS) - 1);
}

#[test]
fn nothing_people_paste_can_crash_the_reader() {
    let mut rng = Rng::new(77);
    let bag: Vec<char> = "0Zาฺ์๐🐧\u{200b}\n-/ขๅéＡ".chars().collect();
    for _ in 0..20_000 {
        let long = rng.below(14);
        let text: String = (0..long).map(|_| bag[rng.below(bag.len())]).collect();
        if let Ok(code) = MapCode::read(&text) {
            assert_eq!(MapCode::read(&code.text()), Ok(code), "{text:?}");
        }
    }
}

#[test]
fn the_thai_keyboard_works_with_shift_held_too() {
    // แป้นเกษมณีตอนกด Shift ค้าง เพราะรหัสเป็นตัวพิมพ์ใหญ่คนจึงกดค้างไว้
    let keys = "ERTYPASDFGHJKCVBNIOL";
    let shifted = "ฎฑธํญฤฆฏโฌ็๋ษฉฮฺ์ณฯศ";
    assert_eq!(keys.chars().count(), shifted.chars().count());
    for (latin, thai) in keys.chars().zip(shifted.chars()) {
        assert!(digit_of(latin).is_some());
        assert_eq!(digit_of(thai), digit_of(latin), "ปุ่ม {latin}");
    }
    for (value, thai) in "๐๑๒๓๔๕๖๗๘๙".chars().enumerate() {
        assert_eq!(digit_of(thai), Some(value as u64));
    }
}
