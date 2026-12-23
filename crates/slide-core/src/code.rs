//! รหัสแมพ 8 ตัว เช่น `K7QF-2M9P`
//!
//! 40 บิต = รุ่นตัวสุ่ม 2 · ระดับ 2 · วิธีวางหิน 3 · ความหนาแน่น 2 · เมล็ด 26 · ตัวตรวจ 5
//! ใช้ตัวอักษรชุด Crockford ที่ไม่มี I L O U จึงอ่านไม่สับสนกับเลข 1 กับ 0
//!
//! แก้วิธีสุ่มจนด่านเปลี่ยน ต้องขยับ [`GENERATOR`] แล้วเก็บทางเดิมไว้ให้รหัสเก่า

use crate::level::{Density, Level};
use crate::place::Method;

/// รุ่นของตัวสุ่มที่รหัสอ้างถึง
pub const GENERATOR: u64 = 0;
/// จำนวนบิตของเมล็ด
pub const SEED_BITS: u32 = 26;

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// แป้นไทยเกษมณีที่ตำแหน่งเดียวกับแป้นอังกฤษ ใช้ตอนลืมสลับแป้น
const THAI_KEYS: &str = concat!(
    "ๅ1ภ4ถ5ุ6ึ7ค8ต9จ0ๆQไWำEพRะT",
    "ัYรIนOยPฟAหSกDดFเG้H่JาKสL",
    "ผZปXแCอVิBืNทMฎEฑRธTํYณIฯO",
    "ญPฤAฆSฏDโFฌG็H๋JษKศLฉCฮVฺB",
    "์N๑1๒2๓3๔4๕5๖6๗7๘8๙9๐0",
);

/// สูตรของด่านหนึ่งด่าน รหัสแมพคือสูตรนี้ที่เขียนสั้น
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapCode {
    /// ระดับความยาก
    pub level: Level,
    /// วิธีวางหิน · `None` ให้เมล็ดเลือกเอง
    pub method: Option<Method>,
    /// หินมากหรือน้อย
    pub density: Density,
    /// เมล็ด ใช้แค่ 26 บิตล่าง
    pub seed: u32,
}

/// ทำไมอ่านรหัสไม่ได้
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeError {
    /// ยาวไม่ครบ 8 ตัว
    Length,
    /// มีตัวที่ใช้ในรหัสไม่ได้
    Letter,
    /// ตัวตรวจไม่ตรง พิมพ์ผิดตัวใดตัวหนึ่ง
    Mistyped,
    /// เป็นรหัสของตัวสุ่มรุ่นที่ไม่รู้จัก
    Unknown,
}

fn checksum(body: u64) -> u64 {
    // เศษจากการหารด้วย 31 จับการพิมพ์ผิดหนึ่งตัวและสลับสองตัวติดกันได้
    let mut sum = 0;
    for place in 0..7 {
        let digit = (body >> (5 * place)) & 31;
        sum = (sum + digit * (place + 2)) % 31;
    }
    sum
}

impl MapCode {
    /// เขียนเป็นรหัส
    #[must_use]
    pub fn text(&self) -> String {
        let method = self.method.map_or(0, |m| u64::from(m.index()) + 1);
        let seed = u64::from(self.seed) & ((1 << SEED_BITS) - 1);
        let body = (GENERATOR << 33)
            | (u64::from(self.level.index()) << 31)
            | (method << 28)
            | (u64::from(self.density.index()) << SEED_BITS)
            | seed;
        let all = (body << 5) | checksum(body);
        let mut out = String::with_capacity(9);
        for place in (0..8).rev() {
            if place == 3 {
                out.push('-');
            }
            let digit = ((all >> (5 * place)) & 31) as usize;
            out.push(char::from(ALPHABET.get(digit).copied().unwrap_or(b'0')));
        }
        out
    }

    /// อ่านรหัสที่คนพิมพ์ · รับตัวเล็ก ขีด ช่องว่าง และแป้นที่ค้างภาษาไทย
    ///
    /// # Errors
    /// บอกว่ารหัสผิดตรงไหน ดู [`CodeError`]
    pub fn read(text: &str) -> Result<Self, CodeError> {
        let mut all: u64 = 0;
        let mut count = 0;
        // แป้นค้างภาษาไทย ปุ่ม 2 ได้ / ปุ่ม 3 ได้ - และปุ่มขีดได้ ข
        let thai = text.chars().any(|c| THAI_KEYS.contains(c) && !c.is_ascii());
        for typed in text.trim().chars() {
            let raw = match typed {
                '/' if thai => '2',
                '-' if thai => '3',
                'ข' => '-',
                other => other,
            };
            if raw == '-' || raw.is_whitespace() {
                continue;
            }
            let digit = digit_of(raw).ok_or(CodeError::Letter)?;
            count += 1;
            if count > 8 {
                return Err(CodeError::Length);
            }
            all = (all << 5) | digit;
        }
        if count != 8 {
            return Err(CodeError::Length);
        }
        let body = all >> 5;
        if checksum(body) != all & 31 {
            return Err(CodeError::Mistyped);
        }
        if body >> 33 != GENERATOR {
            return Err(CodeError::Unknown);
        }
        let method = match (body >> 28) & 7 {
            0 => None,
            n => Some(Method::from_index((n - 1) as u8).ok_or(CodeError::Unknown)?),
        };
        Ok(Self {
            level: Level::from_index(((body >> 31) & 3) as u8).ok_or(CodeError::Unknown)?,
            method,
            density: Density::from_index(((body >> SEED_BITS) & 3) as u8)
                .ok_or(CodeError::Unknown)?,
            seed: (body & ((1 << SEED_BITS) - 1)) as u32,
        })
    }
}

fn digit_of(raw: char) -> Option<u64> {
    let key = if raw.is_ascii() {
        raw
    } else {
        let mut keys = THAI_KEYS.chars();
        loop {
            let (thai, latin) = (keys.next()?, keys.next()?);
            if thai == raw {
                break latin;
            }
        }
    };
    let letter = match key.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        other => other,
    };
    ALPHABET
        .iter()
        .position(|&a| char::from(a) == letter)
        .map(|i| i as u64)
}

#[cfg(test)]
mod tests {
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
}
