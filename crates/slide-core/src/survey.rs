//! เทียบวิธีวางหินด้วยตัวเลข สุ่มเท่ากันทุกวิธีแล้วดูว่าได้ด่านแบบไหน

use crate::level::{Level, attempt};
use crate::place::Method;
use crate::rng::Rng;

/// ผลรวมของวิธีหนึ่งวิธี
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    /// สุ่มทั้งหมด
    pub tried: u32,
    /// ผ่านเกณฑ์
    pub passed: u32,
    /// คัดทิ้งตามเหตุผล เรียงแบบ [`crate::level::Reject::ALL`]
    pub rejected: [u32; 5],
    /// จุดหยุดรวมของด่านที่ผ่าน
    pub stops: u32,
    /// ความลวงรวมของด่านที่ผ่าน
    pub decoys: u32,
}

/// สุ่ม `runs` ด่านด้วยวิธีเดียว
#[must_use]
pub fn survey(level: Level, method: Method, runs: u32, seed: u64) -> Tally {
    let rules = level.rules();
    let mut rng = Rng::new(seed ^ (u64::from(method.index()) << 48));
    let mut tally = Tally::default();
    for _ in 0..runs {
        tally.tried += 1;
        let rocks = rng.between(rules.rocks.0, rules.rocks.1);
        match attempt(method, &rules, rocks, &mut rng) {
            Ok(c) => {
                tally.passed += 1;
                tally.stops += c.report.stops.len() as u32;
                tally.decoys += c.decoys;
            }
            Err((_, why)) => {
                if let Some(n) = tally.rejected.get_mut(usize::from(why.index())) {
                    *n += 1;
                }
            }
        }
    }
    tally
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_try_is_counted_once() {
        for method in Method::ALL {
            let t = survey(Level::Medium, method, 400, 1);
            assert_eq!(t.tried, 400);
            assert_eq!(t.passed + t.rejected.iter().sum::<u32>(), 400);
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_table() {
        let once = || survey(Level::Easy, Method::Spread, 300, 7);
        assert_eq!(once(), once());
        assert_ne!(once(), survey(Level::Easy, Method::Spread, 300, 8));
    }

    #[test]
    fn totals_only_come_from_maps_that_passed() {
        let none = survey(Level::Easy, Method::Scatter, 0, 7);
        assert_eq!(none, Tally::default());
        for method in Method::ALL {
            let t = survey(Level::Easy, method, 600, 7);
            assert!(t.passed > 0, "{method:?}");
            // ด่านที่ผ่านมีจุดหยุดมากกว่าความยาวเฉลยที่สั้นที่สุดเสมอ
            assert!(t.stops > t.passed * 4, "{method:?}");
            assert!(t.decoys > 0, "{method:?}");
        }
    }
}
