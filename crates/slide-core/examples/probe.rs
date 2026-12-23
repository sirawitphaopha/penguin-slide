//! วัดว่าแต่ละระดับกับแต่ละวิธีสุ่มด่านได้เร็วแค่ไหน และโมเดลแต่ละชิ้นหนักเท่าไหร่
//!
//! `cargo run --release --example probe`

use slide_core::code::MapCode;
use slide_core::level::{Density, Level, make};
use slide_core::model::{Part, sculpt};
use slide_core::place::Method;
use std::time::Instant;

fn main() {
    println!("ระดับ วิธี | ทำได้จาก 15 | สุ่มเฉลี่ย | มากสุด ms | เฉลยเฉลี่ย | ใช้หนามในเฉลย");
    for level in Level::ALL {
        for method in Method::ALL {
            let (mut ok, mut tried, mut slow, mut best, mut hurt) = (0, 0, 0.0_f64, 0, 0);
            for seed in 0..15 {
                let start = Instant::now();
                let made = make(MapCode {
                    level,
                    method: Some(method),
                    density: Density::Any,
                    seed,
                });
                slow = slow.max(start.elapsed().as_secs_f64() * 1e3);
                if let Some(m) = made {
                    ok += 1;
                    tried += m.tried;
                    best += m.chosen.best();
                    hurt += u32::from(m.chosen.path.last().is_some_and(|p| p.1 < 3));
                }
            }
            let n = ok.max(1);
            println!(
                "{level:?} {method:?} | {ok} | {} | {slow:.0} | {:.1} | {hurt}",
                tried / n,
                f64::from(best) / f64::from(n)
            );
        }
    }
    for part in Part::ALL {
        let start = Instant::now();
        let m = sculpt(part, 1);
        println!(
            "{part:?} {} จุด {} สามเหลี่ยม {:.0} ms",
            m.points(),
            m.indices.len() / 3,
            start.elapsed().as_secs_f64() * 1e3
        );
    }
}
