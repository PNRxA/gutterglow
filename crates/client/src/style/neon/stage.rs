//! The yard where signs go to die: a slab made of a fallen marquee, letters and frames behind it, one great wheel.
use super::glass::{GLASS, View, bulb, fittings, tube};
use super::sign::{bent, curve};
use crate::kit::Tris;
use godot::builtin::Color;
use gutterglow_stage::ease::{hash, smooth};
use gutterglow_stage::fight::{EDGE, PLATFORMS};
use gutterglow_stage::{Vec3, vec3};

const RED: f32 = 1.0 / 8.0;
const TEAL: f32 = 2.0 / 8.0;
const CREAM: f32 = 3.0 / 8.0;
const BLUE: f32 = 4.0 / 8.0;
const OCHRE: f32 = 5.0 / 8.0;

fn paint(v: f32, p: f32, seed: f32, edge: f32) -> Color {
    Color::from_rgba(v, p, seed.fract(), edge)
}

/// A bar from a to b, `w` wide, `h` high.
fn bar(l: &mut Tris, a: Vec3, b: Vec3, w: f32, h: f32, c: Color) {
    let d = (b - a).normalize_or(Vec3::Y);
    let s = if d.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
    let x = d.cross(s).normalize() * w * 0.5;
    let y = x.cross(d).normalize() * h * 0.5;
    let k = [-x - y, x - y, x + y, y - x];
    for i in 0..4 {
        let j = (i + 1) % 4;
        l.quad([a + k[i], a + k[j], b + k[j], b + k[i]], c);
    }
    l.quad([a + k[3], a + k[2], a + k[1], a + k[0]], c);
    l.quad([b + k[0], b + k[1], b + k[2], b + k[3]], c);
}

/// A lattice girder.
fn truss(l: &mut Tris, a: Vec3, b: Vec3, size: f32, n: usize, t: f32, c: Color) {
    let d = (b - a).normalize();
    let s = if d.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
    let x = d.cross(s).normalize() * size * 0.5;
    let y = x.cross(d).normalize() * size * 0.5;
    let k = [-x - y, x - y, x + y, y - x];
    for o in k {
        bar(l, a + o, b + o, t, t, c);
    }
    for i in 0..n {
        let (p, q) = (
            a.lerp(b, i as f32 / n as f32),
            a.lerp(b, (i + 1) as f32 / n as f32),
        );
        for j in 0..4 {
            let m = (j + 1) % 4;
            let (u, v) = if i % 2 == 0 { (j, m) } else { (m, j) };
            bar(l, p + k[u], q + k[v], t * 0.6, t * 0.6, c);
        }
    }
}

/// A cable that hangs through by `sag`.
fn cable(l: &mut Tris, a: Vec3, b: Vec3, sag: f32, r: f32, c: Color) {
    let n = 14;
    let p: Vec<Vec3> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            a.lerp(b, t) - Vec3::Y * (sag * 4.0 * t * (1.0 - t))
        })
        .collect();
    for w in p.windows(2) {
        bar(l, w[0], w[1], r, r, c);
    }
}

/// Where a sign hangs: middle, size, turned in the picture, turned about the upright.
#[derive(Clone, Copy)]
pub struct Place {
    at: Vec3,
    s: f32,
    roll: f32,
    turn: f32,
}
impl Place {
    fn p(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let (s, c) = self.roll.to_radians().sin_cos();
        let (x, y) = ((x * c - y * s) * self.s, (x * s + y * c) * self.s);
        let (s, c) = self.turn.to_radians().sin_cos();
        self.at + vec3(x * c + z * s, y, z * c - x * s)
    }
}

/// A letter built as a tray: strokes with a back, side walls standing up towards us.
fn letter(l: &mut Tris, strokes: &[&[(f32, f32)]], o: Place, w: f32, deep: f32, c: Color) {
    let wall = Color { a: c.a + 0.10, ..c };
    let inner = Color { r: c.r * 0.55, ..c };
    for s in strokes {
        let n = s.len();
        let closed = n > 2 && s[0] == s[n - 1];
        for i in 0..n - 1 {
            let (a, b) = (s[i], s[i + 1]);
            let d = (b.0 - a.0, b.1 - a.1);
            let k = (d.0 * d.0 + d.1 * d.1).sqrt();
            let u = (d.0 / k, d.1 / k);
            let e = w * 0.5;
            // each piece runs on under its neighbour
            let ext = |last: bool| if closed || !last { e * 0.42 } else { 0.0 };
            let (e0, e1) = (ext(i == 0), ext(i == n - 2));
            let q = |t: f32, side: f32, z: f32| {
                let (x, y, m) = if t < 0.5 {
                    (a.0, a.1, -e0)
                } else {
                    (b.0, b.1, e1)
                };
                o.p(
                    x + u.0 * m - u.1 * side * e,
                    y + u.1 * m + u.0 * side * e,
                    z,
                )
            };
            l.quad(
                [
                    q(0.0, -1.0, 0.0),
                    q(1.0, -1.0, 0.0),
                    q(1.0, 1.0, 0.0),
                    q(0.0, 1.0, 0.0),
                ],
                inner,
            );
            for g in [-1.0, 1.0] {
                l.quad(
                    [
                        q(0.0, g, 0.0),
                        q(1.0, g, 0.0),
                        q(1.0, g, deep),
                        q(0.0, g, deep),
                    ],
                    wall,
                );
            }
            if !closed && i == 0 {
                l.quad(
                    [
                        q(0.0, -1.0, 0.0),
                        q(0.0, 1.0, 0.0),
                        q(0.0, 1.0, deep),
                        q(0.0, -1.0, deep),
                    ],
                    wall,
                );
            }
            if !closed && i == n - 2 {
                l.quad(
                    [
                        q(1.0, -1.0, 0.0),
                        q(1.0, 1.0, 0.0),
                        q(1.0, 1.0, deep),
                        q(1.0, -1.0, deep),
                    ],
                    wall,
                );
            }
        }
    }
}

/// A flat shape with thickness; must be star-shaped seen from its middle.
fn plate(l: &mut Tris, p: &[(f32, f32)], o: Place, deep: f32, c: Color) {
    let n = p.len();
    let m = p.iter().fold((0.0, 0.0), |a, q| {
        (a.0 + q.0 / n as f32, a.1 + q.1 / n as f32)
    });
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let (f0, f1, f2) = (
            o.p(a.0, a.1, deep),
            o.p(b.0, b.1, deep),
            o.p(m.0, m.1, deep),
        );
        l.quad([f0, f1, f2, f2], c);
        l.quad(
            [o.p(a.0, a.1, 0.0), o.p(b.0, b.1, 0.0), f1, f0],
            Color { a: c.a + 0.12, ..c },
        );
    }
}

const LETTER_A: &[&[(f32, f32)]] = &[
    &[(-0.42, -0.6), (0.0, 0.6), (0.42, -0.6)],
    &[(-0.26, -0.18), (0.26, -0.18)],
];
const LETTER_K: &[&[(f32, f32)]] = &[
    &[(-0.32, -0.6), (-0.32, 0.6)],
    &[(0.38, 0.6), (-0.22, 0.02), (0.40, -0.6)],
];
const LETTER_E: &[&[(f32, f32)]] = &[
    &[(0.34, 0.55), (-0.32, 0.55), (-0.32, -0.55), (0.34, -0.55)],
    &[(-0.2, 0.0), (0.22, 0.0)],
];
const LETTER_N: &[&[(f32, f32)]] = &[&[(-0.36, -0.6), (-0.36, 0.6), (0.36, -0.6), (0.36, 0.6)]];
const LETTER_Z: &[&[(f32, f32)]] = &[&[(-0.36, 0.55), (0.36, 0.55), (-0.36, -0.55), (0.36, -0.55)]];
const DIGIT_7: &[&[(f32, f32)]] = &[&[(-0.36, 0.38), (-0.36, 0.56), (0.36, 0.56), (-0.08, -0.6)]];
const ROUND: &[&[(f32, f32)]] = &[&[
    (0.0, 0.6),
    (-0.34, 0.45),
    (-0.44, 0.0),
    (-0.34, -0.45),
    (0.0, -0.6),
    (0.34, -0.45),
    (0.44, 0.0),
    (0.34, 0.45),
    (0.0, 0.6),
]];
const ARROW: &[(f32, f32)] = &[
    (-1.0, 0.22),
    (0.25, 0.22),
    (0.25, 0.55),
    (1.0, 0.0),
    (0.25, -0.55),
    (0.25, -0.22),
    (-1.0, -0.22),
];

/// The thing they fight on.
pub fn slab(l: &mut Tris) {
    let e = EDGE;
    // the deck: sheets of an old billboard, bolted down
    let n = 9;
    for i in 0..n {
        let (a, b) = (
            -e + 2.0 * e * i as f32 / n as f32,
            -e + 2.0 * e * (i + 1) as f32 / n as f32,
        );
        let h = hash(i as u32 + 40);
        l.block(
            vec3(a + 0.008, -0.10, -1.7),
            vec3(b - 0.008, 0.0, 1.66),
            paint(0.42 + 0.2 * h, [0.0, BLUE, 0.0, 0.0, TEAL][i % 5], h, 0.0),
        );
    }
    // the edge that counts: worn bright
    l.block(
        vec3(-e, -0.075, 1.62),
        vec3(e, 0.004, 1.72),
        paint(1.6, 0.0, 0.3, 0.62),
    );
    for s in [-1.0f32, 1.0] {
        let x = s * e;
        l.block(
            vec3(x.min(x - s * 0.09), -0.98, -1.7),
            vec3(x.max(x - s * 0.09), 0.006, 1.74),
            paint(1.5, 0.0, 0.5, 0.42),
        );
    }
    // the face of the marquee: panels between ribs, some missing
    let n = 16;
    for i in 0..n {
        let (a, b) = (
            -e + 0.09 + (2.0 * e - 0.18) * i as f32 / n as f32,
            -e + 0.09 + (2.0 * e - 0.18) * (i + 1) as f32 / n as f32,
        );
        let h = hash(i as u32 + 7);
        if h > 0.86 {
            truss(
                l,
                vec3(a, -0.62, 1.2),
                vec3(b, -0.62, 1.2),
                0.5,
                2,
                0.05,
                paint(0.7, 0.0, h, 0.0),
            );
        } else {
            let z = 1.56 - 0.05 * hash(i as u32 + 90);
            let p = if i % 5 == 2 { CREAM } else { RED };
            l.block(
                vec3(a + 0.012, -0.92, 1.45),
                vec3(b - 0.012, -0.30, z),
                paint(0.42 + 0.25 * h, p, h, 0.0),
            );
        }
        l.block(
            vec3(a - 0.02, -0.95, 1.5),
            vec3(a + 0.02, -0.08, 1.63),
            paint(0.9, 0.0, h, 0.05),
        );
    }
    l.block(
        vec3(-e + 0.05, -0.30, 1.42),
        vec3(e - 0.05, -0.08, 1.58),
        paint(0.5, BLUE, 0.2, 0.0),
    );
    l.block(
        vec3(-e, -1.02, 1.38),
        vec3(e, -0.94, 1.66),
        paint(1.0, 0.0, 0.8, 0.16),
    );
    l.block(
        vec3(-e + 0.05, -1.0, -1.65),
        vec3(e - 0.05, -0.1, 1.3),
        paint(0.15, 0.0, 0.1, 0.0),
    );
    // under it the frame it fell with
    let c = paint(0.8, 0.0, 0.6, 0.03);
    truss(
        l,
        vec3(-e + 0.8, -1.55, 0.9),
        vec3(e - 0.8, -1.55, 0.9),
        0.75,
        18,
        0.07,
        c,
    );
    truss(
        l,
        vec3(-e + 1.6, -1.6, -0.8),
        vec3(e - 1.6, -1.6, -0.8),
        0.75,
        16,
        0.07,
        c,
    );
    for (x, d) in [(-5.6, 7.0), (-1.9, 5.0), (2.4, 5.4), (5.9, 7.0)] {
        truss(
            l,
            vec3(x, -1.9, 0.1),
            vec3(x * 1.12, -1.9 - d, 0.1),
            0.62,
            9,
            0.065,
            c,
        );
    }
    // hanging cable and torn wiring
    for i in 0..16u32 {
        let (h, k) = (hash(i + 200), hash(i + 300));
        let x = -7.6 + 15.2 * h;
        let c = paint(0.25, 0.0, h, 0.0);
        if k > 0.45 {
            cable(
                l,
                vec3(x, -0.98, 1.5),
                vec3(x + 0.6 + 1.5 * k, -0.98, 1.45),
                0.25 + 0.7 * k,
                0.028,
                c,
            );
        } else {
            cable(
                l,
                vec3(x, -0.98, 1.5),
                vec3(x + 0.1 - 0.3 * k, -1.7 - 2.0 * k, 1.5),
                0.05,
                0.025,
                c,
            );
        }
    }
    // what holds it: four cables going up out of sight
    for (x, s) in [(-7.4, -1.0), (7.4, 1.0)] {
        for z in [-1.4f32, 1.2] {
            if z < 0.0 {
                bar(
                    l,
                    vec3(x, 0.0, z),
                    vec3(x + s * 1.6, 16.0, z - 1.0),
                    0.06,
                    0.06,
                    paint(0.6, 0.0, 0.1, 0.05),
                );
            }
        }
        l.block(
            vec3(x - 0.16, 0.0, -1.56),
            vec3(x + 0.16, 0.22, -1.24),
            paint(1.0, 0.0, 0.4, 0.12),
        );
    }
}

/// Two boxes from a row of arrows; the points are cut off, so the way up is not hidden.
pub fn platforms(l: &mut Tris) {
    for (k, (x, y, h)) in PLATFORMS.iter().enumerate() {
        let (a, b) = (x - h, x + h);
        let s = if k == 0 { 1.0 } else { -1.0 };
        l.block(
            vec3(a, y - 0.055, -1.1),
            vec3(b, *y, 1.1),
            paint(0.9, 0.0, 0.2 + *x, 0.05),
        );
        l.block(
            vec3(a, y - 0.06, 1.06),
            vec3(b, y + 0.004, 1.13),
            paint(1.6, 0.0, 0.7, 0.55),
        );
        l.block(
            vec3(a + 0.05, y - 0.40, 0.6),
            vec3(b - 0.05, y - 0.06, 1.02),
            paint(0.5, if k == 0 { TEAL } else { OCHRE }, 0.3, 0.0),
        );
        l.block(
            vec3(a + 0.02, y - 0.44, 0.6),
            vec3(b - 0.02, y - 0.395, 1.08),
            paint(0.9, 0.0, 0.3, 0.14),
        );
        // the head of the arrow hangs from it, bent
        let o = Place {
            at: vec3(x + s * 0.2, y - 0.95, 0.4),
            s: 0.55,
            roll: if k == 0 { -14.0 } else { 194.0 },
            turn: 0.0,
        };
        plate(
            l,
            ARROW,
            o,
            0.12,
            paint(0.55, if k == 0 { TEAL } else { OCHRE }, 0.9, 0.02),
        );
        bar(
            l,
            vec3(x - 0.3, y - 0.42, 0.45),
            vec3(x - 0.3 + s * 0.05, y - 0.85, 0.42),
            0.03,
            0.03,
            paint(0.7, 0.0, 0.0, 0.0),
        );
        bar(
            l,
            vec3(x + 0.45, y - 0.42, 0.45),
            vec3(x + 0.45, y - 0.9, 0.42),
            0.03,
            0.03,
            paint(0.7, 0.0, 0.0, 0.0),
        );
        for q in [a + 0.12, b - 0.12] {
            bar(
                l,
                vec3(q, *y, -0.9),
                vec3(q + (q - x) * 0.12, 15.0, -1.6),
                0.035,
                0.035,
                paint(0.5, 0.0, 0.2, 0.04),
            );
        }
    }
}

/// What stands behind: near frames and letters, then the wheel's scaffold, then the town.
pub fn behind(l: &mut Tris) {
    let c = |s: f32| paint(0.55, 0.0, s, 0.02);
    // scaffold on both sides
    for (x, z) in [(-10.6, -5.5), (-8.0, -6.5), (8.6, -5.5), (11.4, -6.5)] {
        truss(l, vec3(x, -9.0, z), vec3(x, 11.0, z), 0.55, 26, 0.06, c(x));
    }
    for y in [-0.6, 2.7, 6.2] {
        truss(
            l,
            vec3(-12.5, y, -6.0),
            vec3(-7.6, y + 0.1, -6.2),
            0.42,
            9,
            0.05,
            c(y),
        );
        truss(
            l,
            vec3(8.2, y + 0.5, -6.0),
            vec3(13.4, y + 0.4, -6.2),
            0.42,
            9,
            0.05,
            c(y + 0.4),
        );
    }
    let at = |x: f32, y: f32, z: f32, s: f32, roll: f32, turn: f32| Place {
        at: vec3(x, y, z),
        s,
        roll,
        turn,
    };
    letter(
        l,
        LETTER_K,
        at(-9.4, 1.35, -5.0, 2.3, 8.0, 22.0),
        0.26,
        0.5,
        paint(0.6, RED, 0.1, 0.02),
    );
    letter(
        l,
        LETTER_E,
        at(-10.0, 4.8, -5.2, 2.3, -4.0, 15.0),
        0.26,
        0.5,
        paint(0.6, CREAM, 0.7, 0.02),
    );
    letter(
        l,
        LETTER_Z,
        at(9.8, 1.6, -5.2, 2.4, -13.0, -20.0),
        0.26,
        0.5,
        paint(0.6, TEAL, 0.3, 0.02),
    );
    letter(
        l,
        ROUND,
        at(10.4, 5.4, -5.4, 2.5, 5.0, -16.0),
        0.26,
        0.5,
        paint(0.6, OCHRE, 0.9, 0.02),
    );
    // letters that lie about lower down, sunk in the haze
    letter(
        l,
        LETTER_A,
        at(-5.4, -1.0, -9.5, 3.4, 24.0, 10.0),
        0.25,
        0.6,
        paint(0.6, TEAL, 0.35, 0.0),
    );
    letter(
        l,
        LETTER_N,
        at(5.8, -0.6, -10.0, 3.6, -17.0, -12.0),
        0.25,
        0.6,
        paint(0.6, RED, 0.62, 0.0),
    );
    letter(
        l,
        DIGIT_7,
        at(-12.5, 0.8, -12.0, 4.6, -9.0, 20.0),
        0.24,
        0.7,
        paint(0.6, OCHRE, 0.2, 0.0),
    );
    letter(
        l,
        LETTER_E,
        at(13.5, 0.6, -13.0, 4.8, 12.0, -20.0),
        0.24,
        0.7,
        paint(0.6, BLUE, 0.2, 0.0),
    );
    // the wheel: hub, rims, spokes, and the legs it leans on
    let o = wheel();
    let rim = |r: f32| -> Vec<(f32, f32)> {
        (0..=36)
            .map(|i| {
                let a = i as f32 * 10f32.to_radians();
                (a.cos() * r, a.sin() * r)
            })
            .collect()
    };
    for (r, w) in [(1.0, 0.085), (0.60, 0.05), (0.27, 0.06)] {
        let p = rim(r);
        letter(
            l,
            &[&p],
            o,
            w,
            0.35,
            paint(0.55, if r > 0.9 { RED } else { 0.0 }, r, 0.0),
        );
    }
    for i in 0..24 {
        let a = (i as f32 * 15.0f32).to_radians();
        let r1 = if i % 2 == 0 { 1.22 } else { 1.0 };
        bar(
            l,
            o.p(a.cos() * 0.27, a.sin() * 0.27, 0.1),
            o.p(a.cos() * r1, a.sin() * r1, 0.1),
            0.11,
            0.11,
            c(i as f32 * 0.1),
        );
        if i % 2 == 0 {
            // tongues of tin round the rim, two of them gone
            if i != 4 && i != 14 {
                let q = |r: f32, d: f32| (a.cos() * r - a.sin() * d, a.sin() * r + a.cos() * d);
                plate(
                    l,
                    &[q(1.05, -0.085), q(1.30, 0.0), q(1.05, 0.085)],
                    o,
                    0.2,
                    paint(
                        0.5,
                        if i % 4 == 0 { OCHRE } else { RED },
                        0.1 * i as f32,
                        0.0,
                    ),
                );
            }
        }
    }
    for s in [-1.0f32, 1.0] {
        truss(
            l,
            o.at + vec3(s * 0.8, 0.0, -0.8),
            o.at + vec3(s * 5.0, -13.0, -0.8),
            0.8,
            14,
            0.09,
            c(0.7),
        );
    }
    // cables across the yard
    for (a, b, s) in [
        (vec3(-11.0, 7.6, -5.0), vec3(9.0, 8.2, -5.5), 1.4),
        (vec3(-10.5, 6.0, -7.0), vec3(12.0, 6.6, -7.0), 2.6),
        (vec3(-8.0, 2.8, -7.5), vec3(-20.0, 6.0, -9.0), 1.2),
        (vec3(8.6, 3.2, -7.5), vec3(20.0, 5.0, -9.0), 1.4),
    ] {
        cable(l, a, b, s, 0.045, paint(0.2, 0.0, 0.0, 0.0));
    }
    // roofs, water tanks, more dead frames
    for i in 0..26u32 {
        let (a, b, d) = (hash(i + 500), hash(i + 540), hash(i + 580));
        let x = -44.0 + 88.0 * (i as f32 + 0.5 * a) / 26.0;
        let z = -30.0 - 16.0 * b;
        let top = -4.5 + 6.0 * d * d + 2.0 * b + x.abs() * 0.05;
        let w = 1.6 + 2.6 * a;
        let c = paint(0.35, 0.0, a, 0.0);
        l.block(vec3(x - w, -30.0, z - 2.0), vec3(x + w, top, z), c);
        if d > 0.55 {
            for q in [-0.6, 0.6] {
                bar(
                    l,
                    vec3(x + q, top, z),
                    vec3(x + q, top + 1.0, z),
                    0.12,
                    0.12,
                    c,
                );
            }
            l.block(
                vec3(x - 0.9, top + 1.0, z - 1.0),
                vec3(x + 0.9, top + 2.3, z),
                c,
            );
        } else if a > 0.45 {
            truss(
                l,
                vec3(x - w, top + 1.6, z),
                vec3(x + w, top + 1.7, z),
                1.6,
                5,
                0.1,
                c,
            );
        } else {
            bar(l, vec3(x, top, z), vec3(x, top + 2.6, z), 0.09, 0.09, c);
        }
    }
}

/// Close to the lens and out of the way: cables in the upper corners.
pub fn before(l: &mut Tris) {
    let c = paint(0.10, 0.0, 0.0, 0.0);
    cable(
        l,
        vec3(-22.0, 13.0, 3.0),
        vec3(26.0, 14.0, 3.2),
        4.6,
        0.05,
        c,
    );
    cable(
        l,
        vec3(-26.0, 12.0, 2.4),
        vec3(20.0, 15.0, 2.6),
        4.0,
        0.035,
        c,
    );
}

fn wheel() -> Place {
    Place {
        at: vec3(0.4, 3.3, -15.0),
        s: 5.6,
        roll: 0.0,
        turn: 0.0,
    }
}

/// A dead sign that may answer: its line, gas, and where in the row it stands.
pub struct Old {
    p: Vec<Vec3>,
    r: f32,
    hue: [f32; 3],
    /// distance from the wheel's hub, or a number of its own
    turn: f32,
    wheel: bool,
}

pub struct Signs {
    old: Vec<Old>,
    /// place, colour, along the slab
    bulbs: Vec<(Vec3, f32, bool)>,
}

const PINK: [f32; 3] = [1.0, 0.10, 0.45];
const AMBER: [f32; 3] = [1.0, 0.46, 0.08];
const ICE: [f32; 3] = [0.18, 0.62, 1.0];
const WARM: [f32; 3] = [1.0, 0.52, 0.16];

impl Signs {
    pub fn new(fight: bool) -> Self {
        let mut old = vec![];
        let o = wheel();
        for i in 0..24 {
            let a = (i as f32 * 15.0f32 + 7.5).to_radians();
            for (k, (r0, r1)) in [(0.32, 0.56), (0.66, 0.94)].iter().enumerate() {
                if (i * 7 + k * 5) % 11 == 3 {
                    continue; // broken off
                }
                old.push(Old {
                    p: vec![
                        o.p(a.cos() * r0, a.sin() * r0, 0.4),
                        o.p(a.cos() * r1, a.sin() * r1, 0.4),
                    ],
                    r: 0.045,
                    hue: if k == 0 { AMBER } else { PINK },
                    turn: r0 + 0.02 * (i % 3) as f32,
                    wheel: true,
                });
            }
        }
        // a zigzag star in the hub
        let star: Vec<Vec3> = (0..16)
            .map(|i| {
                let a = i as f32 * 22.5f32.to_radians();
                let r = if i % 2 == 0 { 0.23 } else { 0.12 };
                o.p(a.cos() * r, a.sin() * r, 0.4)
            })
            .collect();
        old.push(Old {
            p: bent(&star, true, 0.05),
            r: 0.045,
            hue: ICE,
            turn: 0.0,
            wheel: true,
        });
        let mut free = |q: &[(f32, f32)], o: Place, smooth: bool, hue: [f32; 3], turn: f32| {
            let v: Vec<Vec3> = q.iter().map(|p| o.p(p.0, p.1, 0.35)).collect();
            old.push(Old {
                p: if smooth {
                    curve(&v, 6)
                } else {
                    bent(&v, false, 0.1)
                },
                r: 0.03,
                hue,
                turn,
                wheel: false,
            });
        };
        // an eye on the left, a fish skeleton on the right, both from nowhere
        let e = Place {
            at: vec3(-7.2, 5.6, -8.0),
            s: 1.25,
            roll: 7.0,
            turn: 12.0,
        };
        free(
            &[
                (-1.0, 0.0),
                (-0.5, 0.42),
                (0.0, 0.54),
                (0.5, 0.42),
                (1.0, 0.0),
            ],
            e,
            true,
            ICE,
            0.1,
        );
        free(
            &[
                (-1.0, -0.06),
                (-0.5, -0.38),
                (0.0, -0.46),
                (0.5, -0.38),
                (1.0, -0.06),
            ],
            e,
            true,
            ICE,
            0.16,
        );
        free(
            &[
                (0.0, 0.33),
                (-0.3, 0.12),
                (-0.24, -0.2),
                (0.05, -0.32),
                (0.3, -0.1),
                (0.24, 0.2),
                (0.05, 0.33),
            ],
            e,
            true,
            PINK,
            0.24,
        );
        for i in 0..5 {
            let a = (150.0 - 30.0 * i as f32).to_radians();
            free(
                &[
                    (a.cos() * 0.95, 0.25 + a.sin() * 0.42),
                    (a.cos() * 1.2, 0.25 + a.sin() * 0.75),
                ],
                e,
                false,
                PINK,
                0.3 + 0.04 * i as f32,
            );
        }
        let g = Place {
            at: vec3(7.4, 6.2, -8.5),
            s: 1.2,
            roll: -8.0,
            turn: -12.0,
        };
        free(
            &[
                (-1.0, 0.0),
                (-0.72, 0.36),
                (-0.38, 0.30),
                (-0.30, 0.0),
                (-0.38, -0.30),
                (-0.72, -0.36),
                (-1.0, 0.0),
            ],
            g,
            true,
            AMBER,
            0.15,
        );
        free(&[(-0.28, 0.0), (0.92, 0.0)], g, false, AMBER, 0.2);
        for i in 0..4 {
            let x = -0.05 + 0.24 * i as f32;
            let h = 0.34 - 0.06 * i as f32;
            free(
                &[(x + 0.12, h), (x, 0.0), (x + 0.12, -h)],
                g,
                false,
                ICE,
                0.26 + 0.05 * i as f32,
            );
        }
        free(
            &[
                (1.35, 0.36),
                (0.95, 0.0),
                (1.35, -0.36),
                (1.22, 0.0),
                (1.35, 0.33),
            ],
            g,
            false,
            AMBER,
            0.5,
        );
        let mut bulbs = vec![];
        let n = 41;
        for i in 0..n {
            let x = -EDGE + 0.25 + (2.0 * EDGE - 0.5) * i as f32 / (n - 1) as f32;
            if hash(i as u32 + 11) < 0.84 {
                bulbs.push((vec3(x, -0.19, 1.61), 0.052, true));
            }
        }
        if fight {
            for (x, y, h) in PLATFORMS {
                for i in 0..11 {
                    if hash((i as f32 + x * 9.0) as i32 as u32 + 60) < 0.8 {
                        bulbs.push((
                            vec3(
                                x - h + 0.18 + (2.0 * h - 0.36) * i as f32 / 10.0,
                                y - 0.23,
                                1.05,
                            ),
                            0.045,
                            false,
                        ));
                    }
                }
            }
        }
        for i in 0..48 {
            let a = (i as f32 * 7.5f32).to_radians();
            if hash(i + 700) < 0.8 {
                bulbs.push((o.p(a.cos(), a.sin(), 0.45), 0.085, false));
            }
        }
        Self { old, bulbs }
    }

    /// `calls`: place, strength and age of the great blows. `calm`: no answer from the bulbs' chase.
    pub fn draw(
        &self,
        l: &mut Tris,
        v: &View,
        t: f32,
        calls: &[(Vec3, f32, f32)],
        air: &mut Vec<(Vec<Vec3>, [f32; 3], f32)>,
    ) {
        for (i, s) in self.old.iter().enumerate() {
            let mut lit = 0.0f32;
            for (_, k, age) in calls {
                // from the hub outwards, twice, then it gives up
                let late = if s.wheel {
                    0.05 + s.turn * 0.42
                } else {
                    0.10 + s.turn * 0.8
                };
                let a = age - late;
                if a > 0.0 {
                    let on = if hash(i as u32 * 17 + (t * 24.0) as u32)
                        < 0.12 + 0.75 * smooth(0.0, 0.10, a)
                    {
                        1.0
                    } else {
                        0.25
                    };
                    let end = 0.35 + 0.55 * k + 0.3 * hash(i as u32 + 5);
                    lit = lit.max(on * k * (1.0 - smooth(end * 0.6, end, a)));
                }
            }
            // some have never quite given up
            if i % 19 == 7 {
                lit = lit.max(
                    0.16 * if hash((t * 9.0) as u32 + i as u32) < 0.7 {
                        1.0
                    } else {
                        0.2
                    },
                );
            }
            let lit = lit * 0.62;
            tube(l, &s.p, s.r, s.hue, GLASS, v, |_| lit);
            if lit > 0.02 {
                air.push((s.p.clone(), s.hue, lit));
            } else if !s.wheel {
                fittings(l, &s.p, s.r, i as u32, v);
            }
        }
        for (i, (p, r, front)) in self.bulbs.iter().enumerate() {
            let mut lit = 0.0f32;
            for (at, k, age) in calls {
                // a wave that runs away from the blow
                let d = (at.x - p.x).abs() / 9.0;
                let a = age - d;
                if a > 0.0 && a < 0.5 {
                    lit = lit.max(k * (1.0 - a / 0.5) * if *front { 0.9 } else { 0.55 });
                }
            }
            if hash(i as u32 * 3 + 1) > 0.90 {
                lit = lit.max(0.22 + 0.10 * hash((t * 15.0) as u32 + i as u32));
            }
            bulb(l, *p, r.max(v.pixel(*p)), WARM, lit * 0.9);
        }
    }
}
