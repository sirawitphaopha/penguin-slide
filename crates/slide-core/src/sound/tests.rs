use super::*;

fn healthy(name: &str, c: &Clip, longest: f32) {
    assert_eq!(c.left.len(), c.right.len(), "{name}");
    assert!(c.seconds() > 0.01 && c.seconds() <= longest, "{name}");
    let all = c.left.iter().chain(&c.right);
    assert!(
        all.clone().all(|v| v.is_finite() && v.abs() <= 1.0),
        "{name}"
    );
    assert!(
        all.fold(0.0_f32, |m, v| m.max(v.abs())) > 0.05,
        "{name} เงียบ"
    );
}

#[test]
fn every_cue_sounds_and_never_clips() {
    for kind in Cue::ALL {
        for variant in 0..3 {
            let c = cue(kind, variant);
            healthy(&format!("{kind:?}"), &c, 4.0);
            // เริ่มกับจบใกล้ศูนย์ ไม่งั้นได้ยินเสียงแป๊ะ
            let ends = [c.left.first(), c.left.last()];
            assert!(ends.iter().flatten().all(|v| v.abs() < 0.06), "{kind:?}");
        }
    }
}

#[test]
fn loops_join_without_a_click() {
    for (name, c) in [("ลม", wind()), ("เพลง", song())] {
        healthy(name, &c, 120.0);
        let jump = (c.left[0] - c.left[c.left.len() - 1]).abs();
        assert!(jump < 0.05, "{name} กระโดด {jump}");
    }
}

#[test]
fn laying_a_voice_respects_place_pan_and_the_loop() {
    let mut c = Clip::silent(1.0);
    c.lay(&[1.0, 1.0], 0.5, 0.8, -1.0);
    let half = RATE as usize / 2;
    assert!((c.left[half] - 0.8).abs() < 1e-6 && c.right[half].abs() < 1e-6);
    c.lay(&[1.0], 0.25, 1.0, 1.0);
    let quarter = RATE as usize / 4;
    assert!((c.right[quarter] - 1.0).abs() < 1e-6 && c.left[quarter].abs() < 1e-6);
    // กลางพอดี สองหูเท่ากัน และเกินปลายแล้ววนกลับไปต้น
    c.lay(&[1.0; 10], 1.0 - 5.0 / RATE as f32, 1.0, 0.0);
    assert!((c.left[2] - c.right[2]).abs() < 1e-6 && c.left[2] > 0.7);
    Clip::default().lay(&[1.0], 0.0, 1.0, 0.0);
}

#[test]
fn levelling_hits_the_target_and_leaves_silence_alone() {
    let mut c = Clip::silent(0.1);
    c.level(0.7);
    assert!(c.left.iter().all(|v| *v == 0.0));
    c.right[3] = -0.02;
    c.level(0.7);
    assert!((c.right[3] + 0.7).abs() < 1e-5);
}

#[test]
fn time_never_goes_negative() {
    assert_eq!((samples(-1.0), samples(0.0), samples(1.0)), (0, 0, 32_000));
}

#[test]
fn cues_die_away_before_they_are_cut() {
    for kind in Cue::ALL {
        let c = cue(kind, 0);
        let end = c.seconds();
        let all = gauge::power(&c.left, 0.0, end);
        assert!(
            gauge::power(&c.left, end * 0.96, end) < all * 0.6,
            "{kind:?} ขาดห้วน"
        );
    }
}

#[test]
fn the_wind_is_soft_and_low() {
    let w = wind();
    assert!((w.seconds() - 12.0).abs() < 0.01);
    assert!(gauge::share_above(&w.left, 2_500.0) < 0.05);
    assert!(w.left != w.right, "สองหูคนละเสียง ฟังกว้าง");
}
