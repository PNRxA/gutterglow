//! Basin Nine, a yard where ships are cut up: a piece of deck hangs in chains from the crane over black water,
//! behind it stands what is left of the ship.
use crate::kit::Tris;
use godot::builtin::Color;
use gutterglow_stage::ease::hash;
use gutterglow_stage::fight::{EDGE, PLATFORMS};
use gutterglow_stage::{Vec3, vec3};
use std::f32::consts::TAU;

/// the slab's near and far border
pub const NEAR: f32 = 1.7;
pub const FAR: f32 = -4.2;

#[derive(Default)]
pub struct Build {
    pub t: Tris,
    seed: u32,
}

impl Build {
    fn kind(&mut self, kind: f32, bright: f32) -> Color {
        self.seed += 1;
        Color::from_rgba(kind, bright, hash(self.seed * 13 + 5), 1.0)
    }
    /// A bar with a rectangular section; `up` gives the direction of its height.
    pub fn bar(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, up: Vec3, c: Color) {
        let d = (b - a).normalize_or(Vec3::X);
        let s = d.cross(up).normalize_or(Vec3::Z) * w * 0.5;
        let u = s.cross(d).normalize_or(Vec3::Y) * h * 0.5;
        let p = |e: Vec3, i: f32, j: f32| e + s * i + u * j;
        for (i0, j0, i1, j1) in [
            (-1.0, -1.0, 1.0, -1.0),
            (1.0, -1.0, 1.0, 1.0),
            (1.0, 1.0, -1.0, 1.0),
            (-1.0, 1.0, -1.0, -1.0),
        ] {
            self.t
                .quad([p(a, i0, j0), p(b, i0, j0), p(b, i1, j1), p(a, i1, j1)], c);
        }
        for e in [a, b] {
            self.t.quad(
                [
                    p(e, -1.0, -1.0),
                    p(e, 1.0, -1.0),
                    p(e, 1.0, 1.0),
                    p(e, -1.0, 1.0),
                ],
                c,
            );
        }
    }
    /// An I-beam lying along a-b with its web upright.
    pub fn girder(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, c: Color) {
        self.bar(a, b, w * 0.18, h, Vec3::Y, c);
        let o = Vec3::Y * (h * 0.5 - h * 0.05);
        self.bar(a + o, b + o, w, h * 0.10, Vec3::Y, c);
        self.bar(a - o, b - o, w, h * 0.10, Vec3::Y, c);
    }
    pub fn tube(&mut self, p: &[Vec3], r: f32, n: usize, c: Color) {
        let mut last: Vec<i32> = vec![];
        for i in 0..p.len() {
            let d = (p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y);
            let s = d
                .cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y })
                .normalize_or(Vec3::X);
            let u = s.cross(d);
            let ring: Vec<i32> = (0..=n)
                .map(|k| {
                    let a = k as f32 / n as f32 * TAU;
                    let o = s * a.cos() + u * a.sin();
                    self.t.vertex(p[i] + o * r, o, c, (0.0, 0.0))
                })
                .collect();
            if i > 0 {
                for k in 0..n {
                    self.t.i.extend([
                        last[k],
                        last[k + 1],
                        ring[k + 1],
                        last[k],
                        ring[k + 1],
                        ring[k],
                    ]);
                }
            }
            last = ring;
        }
    }
    /// Links, each turned a quarter against the one before.
    pub fn chain(&mut self, a: Vec3, b: Vec3, size: f32, c: Color) {
        let d = b - a;
        let n = (d.length() / (size * 1.5)) as usize;
        let d = d.normalize_or(Vec3::Y);
        let s = d
            .cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y })
            .normalize_or(Vec3::X);
        let u = s.cross(d);
        for i in 0..n {
            let m = a + d * (size * 1.5 * (i as f32 + 0.5));
            let (x, _) = if i % 2 == 0 { (s, u) } else { (u, s) };
            let p: Vec<Vec3> = (0..=10)
                .map(|k| {
                    let t = k as f32 / 10.0 * TAU;
                    let long = t.sin().signum() * t.sin().abs().powf(0.7);
                    m + x * (t.cos() * size * 0.52) + d * (long * size)
                })
                .collect();
            self.tube(&p, size * 0.19, 6, c);
        }
    }
    /// A tower of angle iron with crossed struts.
    fn lattice(&mut self, a: Vec3, b: Vec3, w: f32, step: f32, thick: f32, c: Color) {
        let d = (b - a).normalize();
        let s = d
            .cross(if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y })
            .normalize_or(Vec3::X)
            * w
            * 0.5;
        let u = s.cross(d).normalize() * w * 0.5;
        let corner = [s + u, s - u, -s - u, -s + u];
        for o in corner {
            self.bar(a + o, b + o, thick, thick, Vec3::Z, c);
        }
        let n = ((b - a).length() / step).round().max(1.0) as usize;
        for i in 0..n {
            let (p, q) = (
                a.lerp(b, i as f32 / n as f32),
                a.lerp(b, (i + 1) as f32 / n as f32),
            );
            for k in 0..4 {
                let (m, o) = (corner[k], corner[(k + 1) % 4]);
                let (m, o) = if i % 2 == 0 { (m, o) } else { (o, m) };
                self.bar(p + m, q + o, thick * 0.55, thick * 0.55, Vec3::Z, c);
                self.bar(p + m, p + o, thick * 0.55, thick * 0.55, Vec3::Z, c);
            }
        }
    }
    fn lamp(&mut self, p: Vec3, s: Vec3, bright: f32) {
        let c = Color::from_rgba(1.0, bright, 0.5, 1.0);
        self.t.block(p - s, p + s, c);
    }
}

/// The deck's top, far and near face and the hatches' tops: drawn with the wet shader.
pub fn deck(t: &mut Tris) {
    let c = Color::WHITE;
    // torn by the torch at both ends, so not one plain box
    t.block(vec3(-EDGE, -0.42, FAR), vec3(EDGE, 0.0, NEAR), c);
}

pub fn props(platforms: bool) -> Build {
    let mut b = Build::default();
    // ---- under the deck: longitudinals, cross beams, pipes, a torn skirt of plating
    let c = b.kind(0.25, 1.0);
    for z in [1.35, 0.2, -1.2, -2.6, -3.9] {
        b.girder(
            vec3(-EDGE + 0.15, -0.75, z),
            vec3(EDGE - 0.15, -0.75, z),
            0.34,
            0.66,
            c,
        );
    }
    for i in 0..11 {
        let x = -7.5 + 1.5 * i as f32;
        let c = b.kind(0.25, 0.9);
        b.girder(
            vec3(x, -0.72, FAR + 0.1),
            vec3(x, -0.72, NEAR - 0.12),
            0.22,
            0.52,
            c,
        );
        // knee under each beam, cut at some height by the torch
        let l = 0.25 + 0.9 * hash(i * 3 + 1);
        let c = b.kind(0.25, 0.8);
        b.bar(
            vec3(x, -1.0, 1.1),
            vec3(x + 0.05, -1.05 - l, 0.9),
            0.06,
            0.5 * (0.6 + 0.6 * hash(i * 7)),
            Vec3::Z,
            c,
        );
    }
    let c = b.kind(0.0, 0.9);
    for i in 0..15 {
        // what is left of a bulkhead: plates of different length
        let x0 = -5.6 + 0.78 * i as f32;
        let h = 0.35
            + 1.25 * (1.0 - ((x0 + 0.2) / 6.6).powi(2)).max(0.0) * (0.45 + 0.75 * hash(i * 11 + 3));
        b.t.block(vec3(x0, -1.05 - h, -1.24), vec3(x0 + 0.77, -1.05, -1.16), c);
    }
    let c = b.kind(0.0, 1.3);
    let sag = |x0: f32, x1: f32, y: f32, z: f32, s: f32| -> Vec<Vec3> {
        (0..=16)
            .map(|i| {
                let u = i as f32 / 16.0;
                vec3(x0 + (x1 - x0) * u, y - s * 4.0 * u * (1.0 - u), z)
            })
            .collect()
    };
    b.tube(&sag(-7.0, 6.2, -1.15, 1.25, 0.0), 0.085, 10, c);
    b.tube(&sag(-7.6, -1.0, -1.0, 1.55, 0.55), 0.028, 6, c);
    b.tube(&sag(-2.0, 7.4, -1.0, 1.5, 0.85), 0.024, 6, c);
    b.tube(
        &[
            vec3(6.2, -1.15, 1.25),
            vec3(6.4, -1.2, 1.25),
            vec3(6.45, -1.4, 1.25),
            vec3(6.45, -2.1, 1.25),
        ],
        0.085,
        10,
        c,
    );
    // stumps of a rail at the back edge, a bollard, a coaming: things to stand before
    for i in 0..9 {
        let x = -7.6 + 1.9 * i as f32;
        let h = [1.0, 1.02, 0.55, 1.0, 0.2, 0.9, 1.0, 1.01, 0.7][i as usize];
        let c = b.kind(0.0, 1.0);
        b.tube(
            &[
                vec3(x, 0.0, FAR + 0.15),
                vec3(x + 0.05 * (1.0 - h), h, FAR + 0.15),
            ],
            0.028,
            6,
            c,
        );
    }
    let c = b.kind(0.0, 1.0);
    b.tube(
        &[
            vec3(-7.6, 1.0, FAR + 0.15),
            vec3(-5.7, 1.0, FAR + 0.15),
            vec3(-4.6, 0.86, FAR + 0.2),
        ],
        0.024,
        6,
        c,
    );
    b.tube(
        &[
            vec3(3.8, 1.0, FAR + 0.15),
            vec3(5.7, 1.0, FAR + 0.15),
            vec3(6.7, 0.93, FAR + 0.1),
        ],
        0.024,
        6,
        c,
    );
    for x in [-6.1, -5.5, 6.3] {
        let c = b.kind(0.25, 0.9);
        b.tube(
            &[vec3(x, 0.0, -3.4), vec3(x, 0.42, -3.4), vec3(x, 0.44, -3.4)],
            0.15,
            14,
            c,
        );
        b.tube(&[vec3(x, 0.42, -3.4), vec3(x, 0.52, -3.4)], 0.20, 14, c);
    }
    // ---- what it hangs from: four chains to a spreader, lugs on the deck
    for (x, z) in [(-7.35, -3.7), (7.35, -3.7), (-7.35, 1.25), (7.35, 1.25)] {
        let c = b.kind(0.25, 1.2);
        if z < 0.0 {
            b.chain(
                vec3(x, 0.12, z),
                vec3(x * 0.82, 15.0, z * 0.5 - 1.0),
                0.17,
                c,
            );
        }
        b.t.block(
            vec3(x - 0.14, 0.0, z - 0.05),
            vec3(x + 0.14, 0.24, z + 0.05),
            c,
        );
    }
    // ---- the hatches: ribbed lids on wire ropes, a caged lamp under each
    if platforms {
        for (x, y, h) in PLATFORMS {
            let c = b.kind(0.25, 1.15);
            b.t.block(
                vec3(x - h + 0.03, y - 0.13, -1.2),
                vec3(x + h - 0.03, y - 0.03, 0.95),
                c,
            );
            let e = b.kind(0.0, 3.2);
            // the edge one lands on: a bright worn angle iron
            b.t.block(vec3(x - h, y - 0.05, 0.93), vec3(x + h, y, 1.0), e);
            b.t.block(vec3(x - h, y - 0.05, -1.25), vec3(x + h, y, -1.18), e);
            b.t.block(vec3(x - h, y - 0.02, -1.2), vec3(x + h, y - 0.002, 0.95), c);
            for i in 0..7 {
                let u = x - h + 0.2 + (2.0 * h - 0.4) * i as f32 / 6.0;
                let c = b.kind(0.25, 0.9);
                b.girder(
                    vec3(u, y - 0.24, -1.1),
                    vec3(u, y - 0.24, 0.9),
                    0.12,
                    0.22,
                    c,
                );
            }
            let c = b.kind(0.25, 0.9);
            b.girder(
                vec3(x - h + 0.1, y - 0.42, 0.55),
                vec3(x + h - 0.1, y - 0.42, 0.55),
                0.12,
                0.18,
                c,
            );
            for (u, z) in [(-1.0, -1.05), (1.0, -1.05), (-1.0, 0.8), (1.0, 0.8)] {
                let top = vec3(x + u * (h - 0.75), y + 8.0, -0.3);
                let c = b.kind(0.25, 0.8);
                b.tube(&[vec3(x + u * (h - 0.1), y - 0.02, z), top], 0.016, 5, c);
                b.t.block(
                    vec3(x + u * (h - 0.1) - 0.05, y, z - 0.05),
                    vec3(x + u * (h - 0.1) + 0.05, y + 0.12, z + 0.05),
                    c,
                );
            }
            b.lamp(vec3(x, y - 0.36, 0.45), vec3(0.17, 0.035, 0.05), 0.55);
        }
    }
    back(&mut b);
    b
}

/// The ship, the crane, the quays.
#[allow(clippy::too_many_lines)]
fn back(b: &mut Build) {
    const WATER: f32 = -7.0;
    // ---- the ship, cut through amidships, seen into: section in x and y, going back in z and towards the left
    let mid = |z: f32| -9.5 + (z + 36.0) * 0.16;
    let half = |y: f32, z: f32| {
        let k = ((y - WATER) / 7.0).clamp(0.0, 1.0);
        let bow = 1.0 - ((-z - 62.0) / 44.0).clamp(0.0, 1.0).powi(2);
        13.0 * (1.0 - (1.0 - k).powi(3)).max(0.05) * bow
    };
    let ys: Vec<f32> = (0..=10).map(|i| WATER + 1.9 * i as f32).collect();
    let zs: Vec<f32> = (0..=12).map(|i| -36.0 - 5.8 * i as f32).collect();
    let top = |i: usize, s: f32| -> bool {
        // plates already taken away near the cut
        let h = hash((i * 17 + (s > 0.0) as usize * 5) as u32);
        h > 0.25
    };
    for s in [-1.0, 1.0] {
        for j in 0..zs.len() - 1 {
            for i in 0..ys.len() - 1 {
                if j < 2 && i > 5 && !top(i + j * 10, s) {
                    continue;
                }
                let p =
                    |i: usize, j: usize| vec3(mid(zs[j]) + s * half(ys[i], zs[j]), ys[i], zs[j]);
                let c = b.kind(0.0, 0.8 + 0.4 * hash((i * 31 + j * 7) as u32));
                b.t.quad([p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)], c);
            }
        }
        // frames: ribs on the inside, standing out at the cut
        for j in 0..5 {
            let z = -35.4 - 2.6 * j as f32;
            let c = b.kind(0.25, 1.0);
            let line: Vec<Vec3> = (0..=20)
                .map(|i| {
                    let y = WATER + 0.95 * i as f32;
                    vec3(mid(z) + s * (half(y, z) - 0.35), y, z)
                })
                .collect();
            for w in line.windows(2) {
                b.bar(w[0], w[1], 0.35, 0.75, Vec3::X, c);
            }
        }
    }
    for (k, y) in [-2.6f32, 1.6, 5.8, 10.0].iter().enumerate() {
        for j in 0..4 {
            let (z0, z1) = (-35.2 - 7.0 * j as f32, -42.2 - 7.0 * j as f32);
            let (w0, w1) = (half(*y, z0), half(*y, z1));
            // ragged at the cut
            let cut = |s: f32| {
                z0 + if j == 0 {
                    -2.5 * hash((k * 5) as u32 + (s > 0.0) as u32)
                } else {
                    0.0
                }
            };
            let c = b.kind(0.25, 0.9);
            for d in [0.0, -0.22] {
                b.t.quad(
                    [
                        vec3(mid(z0) - w0, y + d, cut(-1.0)),
                        vec3(mid(z0) + w0, y + d, cut(1.0)),
                        vec3(mid(z1) + w1, y + d, z1),
                        vec3(mid(z1) - w1, y + d, z1),
                    ],
                    c,
                );
            }
            b.bar(
                vec3(mid(z0) - w0, y - 0.2, z0),
                vec3(mid(z0) + w0, y - 0.2, z0),
                0.3,
                0.6,
                Vec3::Y,
                c,
            );
        }
        // stanchions and bulkheads with doors of light
        for i in 0..7 {
            let u = -0.84 + 0.28 * i as f32;
            let x = mid(-37.0) + u * half(*y, -37.0);
            let c = b.kind(0.25, 0.9);
            b.bar(
                vec3(x, *y, -37.0),
                vec3(x, y + 4.0, -37.0),
                0.28,
                0.28,
                Vec3::Z,
                c,
            );
            if hash((k * 13 + i) as u32) > 0.6 {
                let z = -44.0 - 5.0 * hash((k * 3 + i * 5) as u32);
                let c = b.kind(0.0, 0.7);
                b.t.block(vec3(x, *y, z - 0.2), vec3(x + 3.4, y + 4.0, z), c);
            }
            if hash((k * 19 + i * 3) as u32) > 0.80 {
                b.lamp(vec3(x + 1.2, y + 3.4, -41.0), vec3(0.5, 0.07, 0.07), 0.26);
            }
        }
    }
    // wheelhouse stump on top, far back
    let c = b.kind(0.5, 0.9);
    b.t.block(vec3(-19.0, 12.0, -78.0), vec3(-6.0, 20.0, -68.0), c);
    b.t.block(vec3(-17.0, 20.0, -77.0), vec3(-8.0, 23.0, -69.0), c);

    // ---- the crane on the right that holds everything
    let c = b.kind(0.0, 1.0);
    for (x, z) in [(13.0, -25.0), (21.0, -25.0), (13.0, -33.0), (21.0, -33.0)] {
        b.lattice(
            vec3(x, WATER, z),
            vec3(17.0 + (x - 17.0) * 0.55, 21.0, z),
            1.3,
            2.0,
            0.2,
            c,
        );
    }
    b.lattice(
        vec3(6.0, 11.8, -25.0),
        vec3(24.0, 11.8, -25.0),
        1.1,
        1.6,
        0.16,
        c,
    );
    b.lattice(
        vec3(-26.0, 20.0, -14.0),
        vec3(26.0, 20.0, -14.0),
        1.6,
        2.0,
        0.2,
        c,
    );
    for i in 0..6 {
        // flood bank, two are broken
        let x = 7.4 + 0.85 * i as f32;
        let k = [1.0, 0.9, 0.05, 1.0, 0.8, 0.04][i as usize];
        b.lamp(vec3(x, 11.0, -24.2), vec3(0.32, 0.24, 0.05), k * 1.6);
        b.t.block(vec3(x - 0.38, 10.7, -24.6), vec3(x + 0.38, 11.3, -24.3), c);
    }
    // hook block and slack ropes between crane and ship
    for i in 0..5 {
        let (a, e) = (
            vec3(12.0 - 1.0 * i as f32, 20.0, -25.0),
            vec3(-1.0 - 3.0 * i as f32, 11.0 - 0.6 * i as f32, -36.0),
        );
        let c = b.kind(0.0, 0.7);
        let p: Vec<Vec3> = (0..=14)
            .map(|k| {
                let u = k as f32 / 14.0;
                a.lerp(e, u) - Vec3::Y * (4.0 * u * (1.0 - u) * (2.0 + i as f32))
            })
            .collect();
        b.tube(&p, 0.05, 5, c);
    }
    // ---- quays: left with stacked plate and containers, right far away
    let c = b.kind(0.5, 1.0);
    b.t.block(vec3(-60.0, WATER, -34.0), vec3(-23.5, -3.2, -26.0), c);
    b.t.block(vec3(24.0, WATER, -60.0), vec3(80.0, -3.6, -40.0), c);
    for i in 0..9 {
        let x = -44.0 + 2.5 * i as f32;
        let n = [2, 3, 3, 1, 2, 4, 3, 1, 2][i as usize];
        for k in 0..n {
            let c = b.kind(0.0, 0.75 + 0.6 * hash(i * 5 + k));
            let y = -3.2 + 2.45 * k as f32;
            b.t.block(vec3(x, y, -33.0), vec3(x + 2.4, y + 2.4, -27.5), c);
        }
    }
    for i in 0..7 {
        let x = 27.0 + 6.4 * i as f32;
        let c = b.kind(0.5, 0.8);
        let h = 4.0 + 7.0 * hash(i * 3 + 40);
        b.t.block(vec3(x, -3.6, -58.0), vec3(x + 6.2, h, -48.0), c);
    }
    // lamp posts: far quay left, sodium right
    for (x, y, z, k) in [
        (-21.0, 3.0, -30.0, 0.7),
        (27.0, 0.5, -46.0, 0.6),
        (43.0, 1.0, -47.0, 0.3),
        (-34.0, 9.5, -33.0, 0.3),
    ] {
        let c = b.kind(0.0, 0.8);
        b.tube(&[vec3(x, WATER, z), vec3(x, y + 0.4, z)], 0.09, 6, c);
        b.lamp(vec3(x, y, z + 0.2), vec3(0.4, 0.08, 0.1), k);
    }
    // ---- farthest: chimneys and two more cranes in the haze
    let c = b.kind(0.5, 0.7);
    for (x, h, r) in [
        (22.0, 46.0, 2.3),
        (31.0, 40.0, 2.1),
        (62.0, 34.0, 3.0),
        (-56.0, 38.0, 2.6),
    ] {
        let p: Vec<Vec3> = (0..=8)
            .map(|i| vec3(x, -7.0 + h * i as f32 / 8.0, -112.0))
            .collect();
        b.tube(&p, r, 16, c);
        b.lamp(vec3(x, -8.5 + h, -109.0), vec3(0.3, 0.3, 0.3), 0.25);
    }
    let c = b.kind(0.0, 0.7);
    for (x, s) in [(4.0, 1.0), (48.0, -1.0)] {
        b.lattice(
            vec3(x, WATER, -90.0),
            vec3(x, 24.0, -90.0),
            3.0,
            4.0,
            0.5,
            c,
        );
        b.lattice(
            vec3(x, 22.0, -90.0),
            vec3(x + 24.0 * s, 37.0, -90.0),
            2.0,
            4.0,
            0.4,
            c,
        );
        b.bar(
            vec3(x + 23.5 * s, 37.0, -90.0),
            vec3(x + 23.5 * s, 8.0, -90.0),
            0.2,
            0.2,
            Vec3::Z,
            c,
        );
    }
}

/// Dark things close to the watcher, only at the sides.
pub fn front() -> Build {
    let mut b = Build::default();
    let c = b.kind(0.25, 0.35);
    for s in [-1.0, 1.0] {
        b.chain(vec3(9.6 * s, -6.0, 3.6), vec3(9.2 * s, 12.0, 3.4), 0.20, c);
    }
    b
}

/// Cloud and water, far sheets.
pub fn sky(t: &mut Tris) {
    let c = Color::from_rgb(0.0, 0.0, 0.0);
    t.quad(
        [
            vec3(-160.0, -10.0, -140.0),
            vec3(160.0, -10.0, -140.0),
            vec3(160.0, 110.0, -140.0),
            vec3(-160.0, 110.0, -140.0),
        ],
        c,
    );
    let c = Color::from_rgb(1.0, 0.0, 0.0);
    t.quad(
        [
            vec3(-160.0, -7.0, 6.0),
            vec3(160.0, -7.0, 6.0),
            vec3(160.0, -7.0, -140.0),
            vec3(-160.0, -7.0, -140.0),
        ],
        c,
    );
}

/// Banks of haze between the layers and the beams of the flood.
pub fn mist(t: &mut Tris) {
    for (z, y0, y1, w, k, s) in [
        (-70.0, -7.0, 26.0, 70.0, 0.55, 0.13),
        (-34.0, -7.0, 10.0, 45.0, 0.50, 0.41),
        (-20.0, -8.0, 8.0, 34.0, 0.42, 0.73),
        (-7.0, -4.0, 5.5, 20.0, 0.34, 0.29),
    ] {
        let c = Color::from_rgba(k, 0.0, s, 1.0);
        t.quad(
            [
                vec3(-w, y0, z),
                vec3(w, y0, z),
                vec3(w, y1, z),
                vec3(-w, y1, z),
            ],
            c,
        );
    }
    for i in 0..4u32 {
        let x = 7.6 + 0.95 * i as f32;
        let (a, e) = (
            vec3(x, 11.0, -24.0),
            vec3(-13.0 + 7.0 * i as f32, -6.0, -8.0 - 2.0 * i as f32),
        );
        let c = Color::from_rgba(0.34, 1.0, hash(i + 70), 1.0);
        t.quad(
            [
                a - Vec3::X * 0.25,
                a + Vec3::X * 0.25,
                e + Vec3::X * 3.4,
                e - Vec3::X * 3.4,
            ],
            c,
        );
    }
}
