//! แมพที่คนเก็บไว้ด้วยรหัสเดิมต้องได้แผ่นเดิมทุกช่องตลอดไป
//!
//! `old_codes.txt` จดไว้จากรุ่น 0.1.2 ครบทุกระดับ ทุกวิธีวางหิน ทุกความหนาแน่น
//! ข้อนี้ตกแปลว่าแมพของคนเล่นเปลี่ยน ให้แก้โค้ดกลับ ห้ามแก้ไฟล์ที่จดไว้
//! แถวหนึ่งคือ รหัส แล้วตามด้วยตัวเลขของ `Candidate::pack` หรือ `none` เมื่อรหัสนั้นทำแมพไม่ได้

use slide_core::code::{GENERATOR, MapCode};
use slide_core::level::{Candidate, make};
use std::collections::HashSet;

const KEPT: &str = include_str!("old_codes.txt");

#[test]
fn every_old_code_still_opens_the_same_map() {
    let mut changed = Vec::new();
    for line in KEPT.lines() {
        let (text, want) = line.split_once(' ').unwrap();
        let code = MapCode::read(text).unwrap();
        assert_eq!(code.text(), text, "เขียนรหัสเดิมกลับไม่ได้");
        let now = make(code).map_or_else(
            || "none".to_owned(),
            |m| {
                let numbers: Vec<String> = m.chosen.pack().iter().map(u32::to_string).collect();
                numbers.join(" ")
            },
        );
        if now != want {
            changed.push(text);
        }
    }
    assert!(changed.is_empty(), "แมพเปลี่ยนไป {changed:?}");
}

#[test]
fn the_kept_list_covers_every_recipe() {
    let codes: Vec<MapCode> = KEPT
        .lines()
        .map(|l| MapCode::read(l.split(' ').next().unwrap()).unwrap())
        .collect();
    let recipes: HashSet<String> = codes
        .iter()
        .map(|c| format!("{:?} {:?} {:?}", c.level, c.method, c.density))
        .collect();
    assert_eq!(recipes.len(), 4 * 6 * 4);
    assert_eq!(GENERATOR, 0, "ขยับรุ่นตัวสุ่มแล้วต้องจดชุดใหม่เพิ่ม ชุดเดิมห้ามลบ");
}

#[test]
fn kept_maps_open_from_their_numbers_alone() {
    // แมพที่เก็บในเครื่องคนเล่นเป็นตัวเลขชุดนี้ ต้องเปิดได้โดยไม่ต้องสุ่มใหม่
    for line in KEPT.lines().filter(|l| !l.ends_with("none")) {
        let data: Vec<u32> = line
            .split(' ')
            .skip(1)
            .map(|n| n.parse().unwrap())
            .collect();
        let c = Candidate::unpack(&data).unwrap();
        assert_eq!(c.pack(), data, "{line}");
        assert!(c.best() >= 4, "{line}");
    }
}
