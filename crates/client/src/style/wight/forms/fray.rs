//! Fray: a spine that got out. Down on all fours, vertebrae pushed out through the back, ribs opened into more legs, tail and
//! chain grown into one bone whip with the hook at its end. It runs in bursts; its head does not move while the rest turns.
use super::*;

pub struct Spine;

/// Foot of leg `i` along the ground, own space, from the way covered: stands, then takes a quick step.
fn step(s: &State, x0: f32, stride: f32, phase: f32) -> (f32, f32) {
    let way = s.root.x * s.facing + x0;
    let f = way / stride + phase;
    let (n, k) = (f.floor(), f - f.floor());
    let m = smooth(0.62, 1.0, k);
    let foot = (n + m - phase + 0.5) * stride;
    (
        foot - s.root.x * s.facing,
        0.34 * (m * std::f32::consts::PI).sin(),
    )
}

struct Lay {
    p: [Vec3A; 5],
    head: Vec3A,
    /// which way is up for the back: it rolls, the head does not
    up: Vec3A,
}
fn lay(s: &State) -> Lay {
    let live = s.held.min(1.0);
    let low = s.on(0.02, 0.26) * (1.0 - s.on(0.34, 0.44));
    let pull = s.on(0.50, 0.58) * (1.0 - s.on(0.82, 0.95));
    // the body turns under a head that stays
    let a = s.t * 1.9;
    let roll = live * (24.0 * a.sin() + 10.0 * (a * 2.3).sin() + 16.0 * twitch(s.t, 3));
    let (y, z) = (0.07 * (a * 1.3).cos() * live, 0.20 * a.sin() * live);
    let back = -0.18 * low - 0.22 * pull;
    let p = [
        v(-0.88 + back, 1.06 - 0.26 * low + y, -z),
        v(-0.56 + back, 1.34 - 0.26 * low + y, -z * 0.6),
        v(-0.12 + back, 1.38 - 0.34 * low - y, z * 0.3),
        v(0.76, 1.08 - 0.18 * low, 0.07),
        v(0.92, 1.02 - 0.16 * low, 0.10),
    ];
    Lay {
        p,
        head: p[4],
        up: axis(Vec3A::X, roll) * v(0.1, 1.0, 0.45).normalize(),
    }
}

/// Where a leg made of ribs bends and stands: pair 0..3, side.
fn rib(s: &State, l: &Lay, i: usize, g: f32) -> [Vec3A; 3] {
    let u = i as f32 / 2.0;
    let from = l.p[3].lerp(l.p[1], 0.30 + 0.55 * u) + v(0.0, -0.06, 0.13 * g);
    let (x, y) = step(
        s,
        1.45 - 2.55 * u + 0.18 * g,
        0.85,
        0.37 * i as f32 + if g > 0.0 { 0.0 } else { 0.5 },
    );
    let tap = 0.10 * twitch(s.t, 200 + i as u32 * 2 + (g > 0.0) as u32).max(0.0);
    let mut foot = v(x, y + tap, g * (0.72 + 0.10 * u));
    // at the end they shut round what has been brought
    let shut = s.on(0.78, 0.90) * (1.0 - s.on(0.95, 1.0));
    let prey = s.aim + v(0.30 - 0.30 * u, 0.30 - 0.42 * u, g * 0.22);
    foot = foot.lerp(prey, shut * if i < 2 { 1.0 } else { 0.0 });
    let knee = from.lerp(foot, 0.45)
        + v(
            0.34 - 0.62 * u + 0.10 * g,
            1.02 - 0.16 * u + 0.10 * g - 0.2 * shut,
            g * 0.34,
        );
    [from, knee, foot]
}

/// Tail and chain as one: over the back like a scorpion's, or out and round somebody.
fn whip(s: &State, l: &Lay) -> Vec<Vec3A> {
    let base = l.p[0] + v(-0.10, 0.04, 0.0);
    let w = s.wight;
    let sway = 0.35 * (s.t * 1.4).sin();
    let wind = s.on(0.02, 0.28) * (1.0 - s.on(0.31, 0.36));
    let n = 64;
    let rest = curve(
        &[
            base,
            base + v(-0.80, 0.10 + 0.3 * wind, 0.05),
            base + v(-1.45 - 0.5 * wind, 0.95, sway * 0.5),
            base + v(-1.25 - 0.8 * wind, 2.05 + 0.1 * wind, sway),
            base + v(-0.25 - 0.9 * wind, 2.62 + 0.25 * wind, sway * 0.8),
            base + v(0.75 - 0.6 * wind, 2.42 + 0.2 * wind, sway * 0.4),
            base + v(1.10 - 0.3 * wind, 1.90 + 0.35 * wind, 0.25),
        ],
        n,
    );
    let out = smooth(0.30, 0.40, s.act) * (1.0 - s.on(0.90, 1.0));
    let coil = smooth(0.38, 0.53, s.act);
    let arc = 1.0 - s.on(0.42, 0.52);
    let aim = s.aim;
    let mut r = Vec::with_capacity(n + 1);
    let c = (0.46 * coil).max(1e-4);
    for (i, q) in rest.iter().enumerate() {
        let u = i as f32 / n as f32;
        // it grows out of the back bone by bone
        let small = base + (*q - base) * smooth(0.2, 1.0, w);
        let near = aim + v(-0.55, 0.30, 0.1);
        let p = if u < 1.0 - c {
            let x = u / (1.0 - c);
            let y = (x * std::f32::consts::PI).sin();
            base.lerp(near, x)
                + v(0.0, y * (0.55 + 0.9 * arc), 0.0)
                + v(0.0, 0.10, 0.06) * ((x * 14.0 - s.t * 16.0).sin() * y * (0.4 + arc))
        } else {
            let x = (u - 1.0 + c) / c;
            let a = std::f32::consts::PI + x * coil * 3.1 * std::f32::consts::TAU;
            let rr = 0.80 - 0.10 * x;
            aim + v(a.cos() * rr, 0.32 - 0.95 * x, a.sin() * rr)
        };
        r.push(small.lerp(p, out));
    }
    r
}

impl Form for Spine {
    fn shape(&self, s: &State) -> Shape {
        Shape {
            arm: [1.3; 2],
            fore: [1.35; 2],
            finger: [2.1; 2],
            neck: 1.5,
            thin: 0.82,
            cloth: 1.2,
            strips: 1.8,
            claw: 1.0,
            ..Shape::default()
        }
        .part(s.over)
    }

    fn bones(&self, m: &Model, b: &mut Vec<Affine3A>, s: &State) {
        if s.wight < 0.01 {
            return;
        }
        let old = b.clone();
        let mut d = Doll::new(m, &old);
        let l = lay(s);
        // the chest looks down: what is front in the mesh points to the ground
        let front = -l.up;
        d.trunk(l.p, [front + v(0.5, 0.0, 0.0), front], 0.82, 0.72);
        let tilt = 20.0 * (hash((s.t * 1.3) as u32 + 5) - 0.5);
        let look = (v(1.0, -0.10, 0.34)).normalize();
        d.head(l.head, look, axis(look, tilt) * Vec3A::Y, 1.34);
        for (n, g, k) in [("r", 1.0f32, 0u32), ("l", -1.0, 1)] {
            let (x, y) = step(s, 0.78, 0.95, 0.5 * k as f32);
            let w = v(x, 0.10 + y, 0.40 * g);
            d.arm(n, w, v(-0.35, 1.0, 0.55 * g), [1.45, 1.55], 0.62);
            d.hand(
                n,
                v(1.0, -0.42 + 0.8 * y, 0.22 * g),
                v(0.0, 0.25, -g),
                Grip {
                    base: -6.0 + 8.0 * twitch(s.t, 50 + k),
                    hook: 42.0,
                    fan: 15.0,
                    long: 3.1,
                    size: 1.12,
                },
            );
            let (x, y) = step(s, -0.95, 0.95, 0.25 + 0.5 * k as f32);
            d.leg(
                n,
                v(x, 0.20 + y, 0.36 * g),
                v(-0.3, 1.0, 0.75 * g),
                [1.45, 1.55],
                0.70,
                v(0.85, -0.5, 0.1 * g),
                Vec3A::Y,
            );
        }
        let w = whip(s, &l);
        d.lay("tail", &w[..26], 1.0);
        d.lay("links", &w[24..], 1.1);
        d.done(b, s.wight);
    }

    fn grow(&self, _m: &Model, _skin: &Skin, s: &State, g: &mut Growth) {
        let l = lay(s);
        let w = s.wight;
        // vertebrae, one after the other
        let back = curve(
            &[
                l.p[0] + v(-0.1, 0.0, 0.0),
                l.p[1],
                l.p[2],
                l.p[3],
                l.p[4] + v(-0.12, 0.05, 0.0),
            ],
            30,
        );
        for i in 0..14 {
            let u = (i as f32 + 0.5) / 14.0;
            let pop = smooth(u * 0.75, u * 0.75 + 0.22, w);
            if pop < 0.02 {
                continue;
            }
            let k = (u * 30.0) as usize;
            let (c, d) = (back[k], (back[k + 1] - back[k]).normalize_or(Vec3A::X));
            let up = (l.up - d * d.dot(l.up)).normalize_or(Vec3A::Y);
            let side = d.cross(up);
            let big =
                (0.50 + 0.45 * (u * 2.9 + 0.1).sin()) * (0.65 + 0.6 * hash(i as u32 * 7 + 3)) * pop;
            let o = c + up * 0.10;
            let j = 0.03 * twitch(s.t, 400 + i as u32);
            g.tube(
                &curve(
                    &[
                        c,
                        o + up * 0.20 * big,
                        o + up * 0.44 * big - d * (0.10 * big + j)
                            + side * 0.06 * (hash(i as u32) - 0.5),
                        o + up * 0.62 * big - d * 0.26 * big,
                    ],
                    8,
                ),
                &|u| 0.046 * big * (1.06 - u).powf(1.3),
                6,
                stuff::BONE,
                0.66,
            );
            g.tube(
                &[
                    o - d * 0.07 * big,
                    o - d * 0.03,
                    o + d * 0.03,
                    o + d * 0.07 * big,
                ],
                &|u| 0.085 * big * (1.15 - (u - 0.5).abs()),
                8,
                stuff::BONE,
                0.6,
            );
            for z in [-1.0f32, 1.0] {
                g.tube(
                    &[
                        o,
                        o + side * z * 0.15 * big + up * 0.07,
                        o + side * z * 0.27 * big - d * 0.06,
                    ],
                    &|u| 0.030 * big * (1.05 - u),
                    5,
                    stuff::BONE,
                    0.7,
                );
            }
        }
        // ribs for legs
        for i in 0..3 {
            for z in [-1.0f32, 1.0] {
                let [a, k, f] = rib(s, &l, i, z);
                let pop = smooth(0.30 + 0.12 * i as f32, 0.75 + 0.1 * i as f32, w);
                if pop < 0.02 {
                    continue;
                }
                let (k, f) = (a.lerp(k, pop), a.lerp(f, pop));
                g.tube(
                    &curve(&[a, a.lerp(k, 0.5) + v(0.0, 0.10, z * 0.05), k], 9),
                    &|u| 0.040 - 0.008 * u,
                    6,
                    stuff::BONE,
                    0.52,
                );
                g.tube(
                    &curve(&[k, k.lerp(f, 0.35) + v(0.05, 0.06, z * 0.08), f], 10),
                    &|u| 0.040 * (1.0 - u).powf(0.7) + 0.004,
                    6,
                    stuff::BONE,
                    0.52,
                );
                g.tube(
                    &[k + v(0.0, 0.10, 0.0), k, k - v(0.0, 0.05, 0.0)],
                    &|u| 0.045 * (u * 2.6 + 0.2).sin(),
                    6,
                    stuff::BONE,
                    0.8,
                );
                g.thread(&[a, k, f], &|u| 0.009 * (1.1 - u), 0.4 * w);
            }
        }
        // the whip: bones with thorns
        let p = whip(s, &l);
        let n = p.len() - 1;
        let links = 31;
        for i in 0..links {
            let (a, b) = (i as f32 / links as f32, (i as f32 + 0.86) / links as f32);
            let at = |u: f32| {
                let x = u * n as f32;
                let j = (x as usize).min(n - 1);
                p[j].lerp(p[j + 1], x - j as f32)
            };
            let (q0, q1) = (at(a), at(b));
            let d = (q1 - q0).normalize_or(Vec3A::X);
            let r = (0.108 - 0.050 * a) * smooth(0.25, 0.9, w);
            g.tube(
                &[
                    q0,
                    q0.lerp(q1, 0.2),
                    q0.lerp(q1, 0.55),
                    q0.lerp(q1, 0.85),
                    q1,
                ],
                &|u| r * (1.25 - 1.15 * (u - 0.18).abs()),
                7,
                stuff::BONE,
                0.60,
            );
            let up = d.cross(Vec3A::Z).normalize_or(Vec3A::Y);
            let up = if i < 20 && up.y < 0.0 && s.act < 0.3 {
                -up
            } else {
                up
            };
            g.tube(
                &[
                    q0,
                    q0 + up * r * 2.3 + d * r * 0.4,
                    q0 + up * r * 3.4 - d * r * 1.2,
                ],
                &|u| r * 0.42 * (1.05 - u),
                5,
                stuff::BONE,
                0.85,
            );
        }
        g.thread(&p, &|u| 0.016 * (1.15 - u), 0.55 * w);
        // hook
        let (e, d) = (p[n], (p[n] - p[n - 3]).normalize_or(Vec3A::X));
        let up = d.cross(Vec3A::Z).normalize_or(Vec3A::Y);
        let hook = curve(
            &[
                e,
                e + d * 0.20,
                e + d * 0.36 + up * 0.12,
                e + d * 0.30 + up * 0.32,
                e + d * 0.10 + up * 0.38,
            ],
            14,
        );
        g.tube(&hook, &|u| 0.060 * w * (1.08 - u), 7, stuff::BONE, 1.0);
        // the jaw comes in two
        let open = (0.35
            + 0.25 * (s.t * 2.7).sin().powi(5).abs()
            + 0.5 * s.on(0.24, 0.34) * (1.0 - s.on(0.5, 0.6))
            + 0.3 * s.on(0.78, 0.86))
            * w;
        let h = l.head + v(0.14, 0.02, 0.05);
        for z in [-1.0f32, 1.0] {
            let out = v(0.0, -0.35, z * 0.9 + 0.2);
            let j = curve(
                &[
                    h + v(-0.02, 0.0, 0.06 * z),
                    h + v(0.16, -0.06, 0.07 * z) + out * 0.20 * open,
                    h + v(0.36, -0.10, 0.05 * z) + out * 0.40 * open,
                    h + v(0.54, -0.04, 0.02 * z) + out * 0.28 * open,
                ],
                12,
            );
            g.tube(&j, &|u| 0.040 * w * (1.1 - u), 6, stuff::LIMB, 1.0);
            for t in 1..7 {
                let a = j[t + 3];
                g.tube(
                    &[a, a + (v(0.03, 0.02, -z * 0.10) - out * 0.03) * w],
                    &|u| 0.011 * w * (1.1 - u),
                    4,
                    stuff::BONE,
                    1.0,
                );
            }
        }
    }
    fn loose(&self) -> f32 {
        0.20
    }
}
