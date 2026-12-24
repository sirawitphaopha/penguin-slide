use super::*;

fn check(part: Part, variant: u32) {
    let name = format!("{part:?} แบบ {variant}");
    let m = sculpt(part, variant);
    assert!(m.points() > 200, "{name} มีแค่ {} จุด", m.points());
    assert_eq!(m.positions.len(), m.normals.len());
    assert_eq!(m.positions.len(), m.colors.len());
    assert!(m.positions.iter().chain(&m.normals).all(|v| v.is_finite()));
    assert!(m.colors.iter().all(|c| (0.0..=1.0).contains(c)), "{name}");
    // ผิวปิดสนิท ทุกขอบต้องมีสามเหลี่ยมสองข้างที่เดินสวนกัน
    let mut edges = std::collections::HashSet::new();
    for &[a, b, c] in m.indices.as_chunks::<3>().0 {
        edges.extend([(a, b), (b, c), (c, a)]);
    }
    let open = edges.iter().filter(|(a, b)| !edges.contains(&(*b, *a)));
    assert_eq!(open.count(), 0, "{name} มีรู");
}

#[test]
fn every_part_is_a_closed_clean_mesh() {
    for part in Part::ALL {
        // หินมีหกแบบ มากที่สุดในเกม ชิ้นที่มีแบบเดียวไม่สนเลขแบบ
        for variant in 0..6 {
            check(part, variant);
        }
    }
}

#[test]
fn part_numbers_match_their_order() {
    for (i, part) in Part::ALL.into_iter().enumerate() {
        assert_eq!(Part::from_index(i as u8), Some(part));
    }
    assert_eq!(Part::from_index(12), None);
}

#[test]
fn every_part_faces_outward_and_is_light_enough_for_a_phone() {
    let mut scene = 0;
    for part in Part::ALL {
        let m = sculpt(part, 0);
        assert!(gauge::outward(&m) > 0.92, "{part:?} {}", gauge::outward(&m));
        assert!(gauge::volume(&m) > 0.0, "{part:?} กลับด้าน");
        let normals = gauge::points(&m.normals);
        assert!(
            normals
                .iter()
                .all(|n| (field::length(*n) - 1.0).abs() < 1e-2)
        );
        let most = m.points() as u32;
        assert!(m.indices.iter().all(|&i| i < most));
        // หินกับต้นสนวาดซ้ำหลายสิบต้น ต้องเบากว่าตัวละคร
        let limit = if matches!(part, Part::Rock | Part::Pine) {
            12_000
        } else {
            60_000
        };
        assert!(m.points() < limit, "{part:?} {} จุด", m.points());
        scene += m.points();
    }
    assert!(scene < 200_000, "รวม {scene} จุด");
}

#[test]
fn sculpting_twice_gives_the_same_mesh() {
    for part in Part::ALL {
        let (a, b) = (sculpt(part, 1), sculpt(part, 1));
        assert!(a.positions == b.positions && a.colors == b.colors && a.indices == b.indices);
    }
}

#[test]
fn every_name_gives_its_own_shape() {
    let direct: [(Part, Mesh); 12] = [
        (Part::Body, penguin::body()),
        (Part::Wing, penguin::wing()),
        (Part::Foot, penguin::foot()),
        (Part::Eyes, penguin::eyes()),
        (Part::Scarf, penguin::scarf()),
        (Part::Fish, fish::body()),
        (Part::FishEyes, fish::eyes()),
        (Part::Rock, rock::rock(2)),
        (Part::Pine, pine::pine(2)),
        (Part::Spikes, ice::spikes(2)),
        (Part::Rim, ice::rim(2)),
        (Part::Mound, ice::mound()),
    ];
    for (part, want) in direct {
        assert!(
            sculpt(part, 2).positions == want.positions,
            "{part:?} ได้ชิ้นอื่น"
        );
    }
}
