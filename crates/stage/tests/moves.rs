//! What an animator would complain about, measured over the whole fight.
use gutterglow_stage::Vec3;
use gutterglow_stage::body::Shape;
use gutterglow_stage::fight::EDGE;
use gutterglow_stage::pose::Pose;
use gutterglow_stage::show::{Cast, Sampling, Show};
use gutterglow_stage::{brunt, others, vane};

fn cast() -> Cast {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../godot/assets/fighters/");
    Cast::load(|n| std::fs::read(format!("{dir}{n}.ggf")).unwrap()).unwrap()
}

#[test]
fn planted_feet_do_not_slide() {
    let c = cast();
    let s = Show::new(&c);
    let mut bad = vec![];
    for (f, m) in c.models.iter().enumerate().take(2) {
        let toes = [m.bone("rtoe"), m.bone("ltoe")];
        for i in 1..(s.duration * 120.0) as usize {
            let (t0, t1) = ((i - 1) as f32 / 120.0, i as f32 / 120.0);
            let (a, b) = (
                s.body(f, t0, Sampling::default()),
                s.body(f, t1, Sampling::default()),
            );
            // in hit stop the one who is hit shivers, and the charge trembles
            let calm = s
                .frame(t1, Sampling::default())
                .hits
                .iter()
                .all(|h| !h.frozen)
                && b.charge == 0.0
                && b.facing == a.facing;
            for (k, toe) in toes.iter().enumerate() {
                let (la, lb) = if k == 0 {
                    (a.pose.rl, b.pose.rl)
                } else {
                    (a.pose.ll, b.pose.ll)
                };
                let run = b.vel.x.abs() > 2.0;
                if calm
                    && !run
                    && la.lock > 0.95
                    && lb.lock > 0.95
                    && la.y.abs() < 0.005
                    && lb.y.abs() < 0.005
                    && b.pose.turn < 1.0
                {
                    let p = a.world.transform_point3a(a.bones[*toe].translation);
                    let q = b.world.transform_point3a(b.bones[*toe].translation);
                    let d = (q.x - p.x).abs();
                    // (a lunge may drag the rear foot for a moment)
                    if d > 0.012 {
                        bad.push((f, k, t1, d));
                    }
                }
            }
        }
    }
    assert!(
        bad.len() < 16 && bad.iter().all(|b| b.3 < 0.1),
        "{} slides: {:?}",
        bad.len(),
        &bad[..bad.len().min(40)]
    );
}

#[test]
fn nobody_sinks_into_the_slab() {
    let c = cast();
    let s = Show::new(&c);
    let (mut p, mut n) = (vec![], vec![]);
    let mut bad = vec![];
    for i in 0..(s.duration * 30.0) as usize {
        let t = i as f32 / 30.0;
        for f in 0..2 {
            let b = s.body(f, t, Sampling::default());
            if b.root.x.abs() > EDGE - 0.5 {
                continue;
            }
            c.skin(&b, &mut p, &mut n);
            let low = p
                .iter()
                .map(|v| b.world.transform_point3(*v).y)
                .fold(f32::MAX, f32::min);
            assert!(low.is_finite());
            // a roll or a bounce may brush through for a frame or two, but not deep
            assert!(low > -0.4, "{f} is {low} deep at {t}");
            if low < -0.16 {
                bad.push((
                    f,
                    (t * 100.0).round() / 100.0,
                    (low * 100.0).round() / 100.0,
                ));
            }
        }
    }
    assert!(bad.len() < 8, "{} times: {bad:?}", bad.len());
}

#[test]
fn bones_keep_their_length_in_every_pose() {
    let c = cast();
    let lists: [Vec<(&str, Pose)>; 4] = [
        vane::all(),
        brunt::all(),
        others::imago::all(),
        others::fray::all(),
    ];
    for (w, list) in lists.iter().enumerate() {
        for (name, p) in list {
            let b = c.statue(w, p, Vec3::ZERO, 1.0, 0.0);
            for (i, k) in c.models[w].bones.iter().enumerate().take(32) {
                if k.parent < 0 || k.name.starts_with("weapon") || p.sq != 0.0 {
                    continue;
                }
                let j = k.parent as usize;
                let rest = (c.models[w].rest(i) - c.models[w].rest(j)).length();
                let now = (b.bones[i].translation - b.bones[j].translation).length();
                assert!(
                    (rest - now).abs() < 0.03,
                    "{} {name}: {} is {now}, was {rest}",
                    c.models[w].name,
                    k.name
                );
            }
        }
    }
}

#[test]
fn light_goes_up_in_steps_and_the_winner_is_full() {
    let c = cast();
    let s = Show::new(&c);
    let end = s.body(1, s.duration, Sampling::default());
    assert!(end.fill > 0.99, "{}", end.fill);
    assert!(s.body(0, 0.0, Sampling::default()).fill < 0.08);
    assert!((18.0..23.0).contains(&s.duration), "{}", s.duration);
    assert!(s.events.windows(2).all(|e| e[0].t <= e[1].t));
}

#[test]
fn another_build_keeps_the_body_whole_and_on_its_feet() {
    let c = cast();
    let s = Show::new(&c);
    let shape = Shape {
        arm: [1.3, 1.6],
        fore: [1.3, 1.6],
        finger: [2.0, 3.0],
        neck: 1.8,
        torso: 1.15,
        leg: 1.2,
        thin: 0.8,
        cloth: 1.2,
        strips: 1.8,
        claw: 1.0,
        ..Shape::default()
    };
    let (mut p, mut n) = (vec![], vec![]);
    for i in 0..(s.duration * 5.0) as usize {
        for f in 0..2 {
            let plain = s.body(f, i as f32 / 5.0, Sampling::default());
            let mut b = plain.clone();
            c.reshape(&mut b, &shape);
            c.skin(&b, &mut p, &mut n);
            let m = &c.models[f];
            // no edge of the skin is torn: longest edge in a body part stays short
            for t in &m.tris {
                let part = m.a0[t[0] as usize][0];
                if part < 3.0 {
                    let d = p[t[0] as usize].distance(p[t[1] as usize]);
                    assert!(d < 0.45, "{} edge of {d} m at {}", m.name, i as f32 / 5.0);
                }
            }
            for (toe, l) in [("rtoe", plain.pose.rl), ("ltoe", plain.pose.ll)] {
                if l.lock > 0.95 && plain.pose.tum == 0.0 && plain.pose.sq == 0.0 {
                    let k = m.bone(toe);
                    let d = (b.bones[k].translation.x - l.x).abs();
                    assert!(
                        plain.pose.turn > 1.0 || d < 0.05,
                        "{} {toe} has moved {d} at {}",
                        m.name,
                        i as f32 / 5.0
                    );
                }
            }
        }
    }
}

#[test]
fn the_way_from_the_heart_ends_at_one() {
    for m in &cast().models {
        let v = |part: std::ops::Range<f32>| {
            m.a0.iter()
                .zip(&m.a1)
                .filter(move |a| part.contains(&a.0[0]))
                .map(|a| a.1[2])
        };
        assert!(v(0.0..1.0).fold(9.0, f32::min) < 0.15, "{}", m.name);
        let end = v(0.0..4.0).fold(0.0, f32::max);
        assert!((0.9..1.05).contains(&end), "{} {end}", m.name);
        assert!(
            m.a1.iter().all(|a| (0.0..=1.31).contains(&a[2])),
            "{}",
            m.name
        );
    }
}
