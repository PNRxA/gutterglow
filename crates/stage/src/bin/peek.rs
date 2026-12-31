//! Quick pictures without the engine.
//!   peek rest <out.png>                          all four, rest pose, four sides, in clay
//!   peek fight <out.png> [from=0] [to=20] [fps=30] [cols=8] [size=320] [clay] [close]   frames of the fight; close: camera near
//!   peek events <out.json>
//!   peek poses <fighter> <out.png> [clay] [turn=30] [cols=8] [only=name,name] [size=240]
use glam::{Affine3A, Vec3, Vec3A, vec3};
use gutterglow_stage::{
    body::{Rig, Shape},
    brunt,
    camera::Eye,
    chain::*,
    mesh::Model,
    others,
    pose::Pose,
    raster::*,
    show::{Cast, Sampling, Show},
    vane,
};
use std::path::Path;

fn model(n: &str) -> Model {
    Model::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../godot/assets/fighters/{n}.ggf")),
    )
    .unwrap()
}

fn opt<'a>(a: &'a [String], k: &str) -> Option<&'a str> {
    a.iter().find_map(|s| s.strip_prefix(k)?.strip_prefix('='))
}

/// A pose with its cloth hanging and blowing.
fn posed(m: &Model, r: &Rig, p: &Pose) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut b = vec![];
    r.solve(p, &Shape::default(), &mut b);
    let mut c = Chains::new(m);
    let fly = p.rl.lock < 0.5 && p.ll.lock < 0.5;
    let air = Air {
        wind: Vec3A::new(if fly { -6.0 } else { -2.5 }, 0.3, 0.0),
        floor: if fly { -9.0 } else { 0.0 },
        wing: p.wing,
    };
    for _ in 0..90 {
        c.step(&Affine3A::IDENTITY, &b, &air, 1.0 / 120.0);
    }
    c.write(&Affine3A::IDENTITY, &mut b);
    let (mut v, mut n) = (vec![], vec![]);
    m.skin(&r.skin(&b), &mut v, &mut n);
    (v, n)
}

fn cast() -> Cast {
    Cast::load(|n| {
        std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../godot/assets/fighters/{n}.ggf")),
        )
        .unwrap()
    })
    .unwrap()
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a[0].as_str() {
        "rest" => rest(&a),
        "poses" => poses(&a),
        "fight" => fight(&a),
        "events" => {
            let s = Show::new(&cast());
            std::fs::write(&a[1], s.events_json()).unwrap();
            for h in &s.fight.hits {
                println!(
                    "{:?} {:.3} at {:.2} {:.2}",
                    h.kind,
                    s.fight.clock.real(h.t),
                    h.pos.x,
                    h.pos.y
                );
            }
            println!(
                "ko {:.2}  length {:.2}",
                s.fight.clock.real(s.fight.ko.0),
                s.duration
            );
        }
        _ => panic!("rest, poses, fight, events"),
    }
}

fn poses(a: &[String]) {
    let all = match a[1].as_str() {
        "vane" => vane::all(),
        "brunt" => brunt::all(),
        "imago" => others::imago::all(),
        _ => others::fray::all(),
    };
    let m = model(&a[1]);
    let r = Rig::new(&m);
    let num = |k: &str, d: f32| opt(a, k).map_or(d, |v| v.parse().unwrap());
    let size = num("size", 240.0) as usize;
    let mut tiles = vec![];
    for (n, p) in all {
        if opt(a, "only").is_some_and(|o| !o.split(',').any(|q| n.starts_with(q))) {
            continue;
        }
        let (v, q) = posed(&m, &r, &p.sized(m.size));
        let mut pic = Pic::new(size * 2, size * 2);
        let h = 1.5 * m.height.max(1.9);
        let e = Eye::front(vec3(0.1, h * 0.36, 0.0), h, num("turn", 0.0));
        pic.block(
            &e,
            vec3(-4.0, -0.3, -1.0),
            vec3(4.0, 0.0, 1.0),
            Vec3::splat(0.2),
        );
        let fill = num("fill", 0.0);
        pic.mesh(
            &e,
            &v,
            &q,
            &m.a0,
            &m.tris,
            &Look {
                color: Vec3::from_array(m.color),
                clay: a.iter().any(|s| s == "clay"),
                fill,
                height: m.height,
            },
        );
        let mut t = pic.half();
        t.text(n, 4, 4);
        tiles.push(t);
    }
    sheet(&tiles, (num("cols", 8.0) as usize).min(tiles.len()))
        .save(Path::new(&a[2]))
        .unwrap();
}

fn fight(a: &[String]) {
    let c = cast();
    let s = Show::new(&c);
    let num = |k: &str, d: f32| opt(a, k).map_or(d, |v| v.parse().unwrap());
    let has = |k: &str| a.iter().any(|s| s == k);
    let w = num("size", 320.0) as usize;
    let (from, to, fps) = (num("from", 0.0), num("to", s.duration), num("fps", 30.0));
    let mut tiles = vec![];
    let n = ((to - from) * fps).round() as usize;
    for i in 0..n {
        let t = from + i as f32 / fps;
        let f = s.frame(t, Sampling::default());
        let mut e = f.eye;
        if has("close") {
            let m = (f.fighters[0].root + f.fighters[1].root) * 0.5 + vec3(0.0, 1.1, 0.0);
            e = Eye::front(m, num("h", 4.5), 0.0);
        }
        let mut p = Pic::new(w * 2, w * 9 / 8);
        p.block(
            &e,
            vec3(-8.0, -1.2, -1.6),
            vec3(8.0, 0.0, 1.6),
            Vec3::splat(0.2),
        );
        for (x, y, h) in gutterglow_stage::fight::PLATFORMS {
            p.block(
                &e,
                vec3(x - h, y - 0.18, -1.2),
                vec3(x + h, y, 1.2),
                Vec3::splat(0.22),
            );
        }
        for k in 0..2 {
            let b = &f.fighters[k];
            let (mut v, mut q) = (vec![], vec![]);
            c.skin(b, &mut v, &mut q);
            for x in &mut v {
                *x = b.world.transform_point3(*x);
            }
            for x in &mut q {
                x.x *= b.facing;
            }
            let m = &c.models[k];
            p.mesh(
                &e,
                &v,
                &q,
                &m.a0,
                &m.tris,
                &Look {
                    color: Vec3::from_array(m.color),
                    clay: has("clay"),
                    fill: b.fill,
                    height: m.height,
                },
            );
        }
        for r in &f.ribbons {
            let col = Vec3::from_array(c.models[r.fighter].color);
            for q in r.points.windows(2) {
                p.glow(
                    &e,
                    [q[0].0, q[0].1, q[1].1, q[1].0],
                    col,
                    0.6 * (1.0 - q[1].2 / 0.09).max(0.0),
                );
            }
        }
        for m in &f.motes {
            p.dot(&e, m.pos, m.size, vec3(1.0, 1.0, 0.8));
        }
        for h in &f.hits {
            if h.age < 0.12 {
                p.dot(
                    &e,
                    h.hit.pos,
                    0.1 + 0.25 * h.hit.power * (1.0 - h.age / 0.12),
                    Vec3::ONE,
                );
            }
        }
        let mut t2 = p.half();
        t2.text(&format!("{t:.2}"), 4, 4);
        tiles.push(t2);
    }
    sheet(&tiles, (num("cols", 6.0) as usize).min(tiles.len()))
        .save(Path::new(&a[1]))
        .unwrap();
}

fn rest(a: &[String]) {
    let mut tiles = vec![];
    for n in ["vane", "brunt", "imago", "fray"] {
        let m = model(n);
        let r = Rig::new(&m);
        let (mut p, mut q) = (vec![], vec![]);
        m.skin(&r.skin(&r.at_rest()), &mut p, &mut q);
        for t in [0.0, 45.0, 90.0, 200.0] {
            let mut pic = Pic::new(720, 720);
            let e = Eye::front(vec3(0.0, m.height * 0.52, 0.0), 2.9, t);
            pic.mesh(
                &e,
                &p,
                &q,
                &m.a0,
                &m.tris,
                &Look {
                    color: Vec3::from_array(m.color),
                    clay: true,
                    fill: 0.0,
                    height: m.height,
                },
            );
            tiles.push(pic.half());
        }
    }
    sheet(&tiles, 4).save(Path::new(&a[1])).unwrap();
}
