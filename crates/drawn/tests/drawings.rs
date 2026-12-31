//! What a drawn film must keep to: contacts on time, held drawings, curves that are sound.
use gutterglow_drawn::brush::Mask;
use gutterglow_drawn::film::{FPS, Film};
use gutterglow_drawn::fx;
use gutterglow_drawn::geom::{Field, area};
use gutterglow_stage::show::{Cast, Sampling, Show};
use gutterglow_stage::vec2;

fn cast() -> Cast {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/fighters");
    match Cast::load(|n| std::fs::read(format!("{dir}/{n}.ggf")).unwrap_or_default()) {
        Ok(c) => c,
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn traced_disc_with_hole() {
    let f = Field::by(80, 80, |i| {
        let d = (vec2((i % 80) as f32 + 0.5, (i / 80) as f32 + 0.5) - 40.0).length();
        (30.0 - d).min(d - 10.0)
    });
    let l = f.trace(0.0);
    assert_eq!(l.len(), 2);
    let a: f32 = l.iter().map(|l| area(l)).sum();
    let want = std::f32::consts::PI * (900.0 - 100.0);
    assert!((a.abs() - want).abs() < want * 0.01, "{a} {want}");
    // filled again it covers the same, the hole stays open
    let m = Mask::poly(&l, 80, 80);
    let s: f32 = m.a.iter().sum();
    assert!((s - want).abs() < want * 0.01, "{s} {want}");
}

#[test]
fn contacts_have_their_own_drawing() {
    let show = Show::new(&cast());
    let film = Film::new(cast(), true, vec2(320.0, 180.0), false);
    for h in &show.fight.hits {
        let t = show.fight.clock.real(h.t);
        let i = (t * FPS - 0.01).ceil() as usize;
        let e = film.sheet(h.attacker)[i];
        assert!(
            e.strike > 0.0 && (e.pose - t).abs() < 0.02,
            "{:?} at {t}: {e:?}",
            h.kind
        );
    }
}

#[test]
fn held_and_in_order() {
    let film = Film::new(cast(), true, vec2(320.0, 180.0), false);
    for f in 0..2 {
        let s = film.sheet(f);
        for w in s.windows(2) {
            assert!(w[1].pose >= w[0].pose - 0.001, "{w:?}");
        }
        for (i, e) in s.iter().enumerate() {
            assert!(i as u32 - e.first < 3);
            assert!((e.pose - i as f32 / FPS).abs() < 0.17, "{i} {e:?}");
        }
    }
}

#[test]
fn impact_pictures_are_rare_and_can_be_off() {
    let show = Show::new(&cast());
    let at = |calm| -> Vec<u32> {
        (0..(show.duration * FPS) as u32)
            .filter(|i| fx::mood(&show.frame(*i as f32 / FPS, Sampling::default()), calm).impact)
            .collect()
    };
    let v = at(false);
    assert!((3..9).contains(&v.len()), "{v:?}");
    for w in v.windows(4) {
        assert!(w[3] - w[0] > FPS as u32, "{v:?}");
    }
    assert!(at(true).is_empty());
}
