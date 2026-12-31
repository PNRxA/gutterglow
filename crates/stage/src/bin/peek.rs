//! Quick pictures without the engine.
//!   peek rest <out.png>                          all four, rest pose, four sides, in clay
//!   peek poses <fighter> <out.png> [clay] [turn=30] [cols=8] [only=name,name] [size=240]
use glam::{Affine3A, Vec3, Vec3A, vec3};
use gutterglow_stage::{body::Rig, brunt, camera::Eye, chain::*, mesh::Model, others, pose::Pose, raster::*, vane};
use std::path::Path;

fn model(n: &str) -> Model {
    Model::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../godot/assets/fighters/{n}.ggf"))).unwrap()
}

fn opt<'a>(a: &'a [String], k: &str) -> Option<&'a str> {
    a.iter().find_map(|s| s.strip_prefix(k)?.strip_prefix('='))
}

/// A pose with its cloth hanging and blowing.
fn posed(m: &Model, r: &Rig, p: &Pose) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut b = vec![];
    r.solve(p, &mut b);
    let mut c = Chains::new(m);
    let fly = p.rl.lock < 0.5 && p.ll.lock < 0.5;
    let air = Air { wind: Vec3A::new(if fly { -6.0 } else { -2.5 }, 0.3, 0.0), floor: if fly { -9.0 } else { 0.0 }, wing: p.wing };
    for _ in 0..90 {
        c.step(&Affine3A::IDENTITY, &b, &air, 1.0 / 120.0);
    }
    c.write(&Affine3A::IDENTITY, &mut b);
    let (mut v, mut n) = (vec![], vec![]);
    m.skin(&r.skin(&b), &mut v, &mut n);
    (v, n)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a[0].as_str() {
        "rest" => rest(&a),
        "poses" => poses(&a),
        _ => panic!("rest, poses"),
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
        let (v, q) = posed(&m, &r, &p);
        let mut pic = Pic::new(size * 2, size * 2);
        let h = 1.5 * m.height.max(1.9);
        let e = Eye::front(vec3(0.1, h * 0.36, 0.0), h, num("turn", 0.0));
        pic.block(&e, vec3(-4.0, -0.3, -1.0), vec3(4.0, 0.0, 1.0), Vec3::splat(0.2));
        let fill = num("fill", 0.0);
        pic.mesh(&e, &v, &q, &m.a0, &m.tris, &Look { color: Vec3::from_array(m.color), clay: a.iter().any(|s| s == "clay"), fill, height: m.height });
        let mut t = pic.half();
        t.text(n, 4, 4);
        tiles.push(t);
    }
    sheet(&tiles, (num("cols", 8.0) as usize).min(tiles.len())).save(Path::new(&a[2])).unwrap();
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
                pic.mesh(&e, &p, &q, &m.a0, &m.tris, &Look { color: Vec3::from_array(m.color), clay: true, fill: 0.0, height: m.height });
                tiles.push(pic.half());
            }
        }
        sheet(&tiles, 4).save(Path::new(&a[1])).unwrap();
}
