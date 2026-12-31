//! The place: a drowned vault where dead street lamps were dumped. A piece of road hangs in it on cables like sinews,
//! and behind it, in the fog, something far too large hangs as well.
use godot::builtin::Color;
use gutterglow_stage::ease::{hash, lerp, smooth};
use gutterglow_stage::fight::{EDGE, PLATFORMS};
use gutterglow_stage::{Vec3, vec3};

use crate::kit::Tris;

pub const WATER: f32 = -4.6;
/// where the hanging one is
pub const GIANT: Vec3 = Vec3::new(1.2, -4.6, -25.0);

/// r: how light the stuff is, g: how much it sways, b: 1 wet edge, a: height it hangs from / 40
fn stuff(light: f32, sway: f32, wet: f32) -> Color {
    Color::from_rgba(light, sway, wet, 1.0)
}

/// A bent tube; uv: along in metres, around 0..1.
pub fn tube(l: &mut Tris, path: &[Vec3], r: &dyn Fn(f32) -> f32, cross: usize, c: Color) {
    let n = path.len();
    if n < 2 {
        return;
    }
    let mut a = (path[1] - path[0])
        .cross(vec3(0.31, 0.52, 0.8))
        .normalize_or(Vec3::X);
    let mut long = 0.0;
    let first = l.v.len() as i32;
    for i in 0..n {
        let d = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        a = (a - d * d.dot(a)).normalize_or(Vec3::X);
        let o = d.cross(a);
        if i > 0 {
            long += path[i].distance(path[i - 1]);
        }
        for j in 0..=cross {
            let g = j as f32 / cross as f32 * std::f32::consts::TAU;
            let q = a * g.cos() + o * g.sin();
            l.vertex(
                path[i] + q * r(i as f32 / (n - 1) as f32),
                q,
                c,
                (long, j as f32 / cross as f32),
            );
        }
    }
    let w = cross as i32 + 1;
    for i in 0..n as i32 - 1 {
        for j in 0..cross as i32 {
            let p = first + i * w + j;
            l.i.extend([p, p + w, p + 1, p + 1, p + w, p + w + 1]);
        }
    }
}

/// A curve through points.
pub fn curve(p: &[Vec3], n: usize) -> Vec<Vec3> {
    let m = p.len() - 1;
    (0..=n)
        .map(|i| {
            let x = i as f32 / n as f32 * m as f32;
            let k = (x as usize).min(m - 1);
            let t = x - k as f32;
            let g = |j: i32| p[(k as i32 + j).clamp(0, m as i32) as usize];
            let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
            0.5 * (2.0 * b
                + (c - a) * t
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                + (3.0 * b - a - 3.0 * c + d) * t * t * t)
        })
        .collect()
}
/// Hangs between a and b.
pub fn sag(a: Vec3, b: Vec3, s: f32, n: usize) -> Vec<Vec3> {
    (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            a.lerp(b, u) - Vec3::Y * (s * 4.0 * u * (1.0 - u))
        })
        .collect()
}
/// Several strands twisted round each other: a cable with the skin off.
fn sinew(l: &mut Tris, path: &[Vec3], r: f32, strands: usize, seed: u32, c: Color) {
    for k in 0..strands {
        let o = k as f32 / strands as f32 * std::f32::consts::TAU + hash(seed) * 6.0;
        let turns = 0.55 + 0.4 * hash(seed + k as u32 * 3);
        let mut long = 0.0;
        let q: Vec<Vec3> = path
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if i > 0 {
                    long += p.distance(path[i - 1]);
                }
                let d = (path[(i + 1).min(path.len() - 1)] - path[i.saturating_sub(1)])
                    .normalize_or(Vec3::Y);
                let a = d.cross(vec3(0.2, 0.3, 0.93)).normalize_or(Vec3::X);
                let b = d.cross(a);
                let g = o + long * turns / r.max(0.05) * 0.16;
                // comes apart here and there
                let loose = 1.0
                    + 1.6
                        * (smooth(
                            0.62,
                            0.95,
                            (long * 0.7 / (r * 6.0) + k as f32 + hash(seed + 9) * 9.0).sin(),
                        ));
                *p + (a * g.cos() + b * g.sin()) * r * 0.55 * loose
            })
            .collect();
        tube(l, &q, &|_| r * 0.52, 5, c);
    }
}

/// A street lamp that has died: a post, a neck, a bell for a head that hangs down. `droop` 0..1.
fn lamp(l: &mut Tris, foot: Vec3, tall: f32, side: f32, droop: f32, seed: u32, light: f32) {
    let c = stuff(light, 0.0, 0.0);
    let lean = (hash(seed) - 0.5) * 0.35;
    let k = tall / 6.0;
    let top = foot + vec3(lean * tall, tall, 0.0);
    let reach = side * k * (1.1 + 0.5 * droop);
    let head = top + vec3(reach, -k * (0.2 + 1.9 * droop), 0.2 * k);
    let p = curve(
        &[
            foot,
            foot.lerp(top, 0.5) + vec3(-0.12 * side * k, 0.0, 0.0),
            top,
            top + vec3(reach * 0.55, k * 0.35 * (1.0 - droop * 0.6), 0.1 * k),
            top + vec3(reach * 0.98, -k * 0.6 * droop, 0.2 * k),
            head,
        ],
        22,
    );
    tube(l, &p, &|u| k * lerp(0.13, 0.055, u), 7, c);
    tube(
        l,
        &[foot, foot + Vec3::Y * 0.5 * k, foot + Vec3::Y * 0.9 * k],
        &|u| k * lerp(0.26, 0.15, u),
        8,
        c,
    );
    bell(
        l,
        head,
        vec3(side * 0.35 * (1.0 - droop), -1.0, 0.1),
        k * 0.55,
        c,
    );
}
/// The head of a lamp: neck, shade, a broken glass below.
fn bell(l: &mut Tris, at: Vec3, down: Vec3, r: f32, c: Color) {
    let d = down.normalize();
    let p: Vec<Vec3> = [0.0, 0.25, 0.5, 0.75, 1.0, 1.05, 1.3, 1.5]
        .iter()
        .map(|x| at + d * (r * *x))
        .collect();
    let w = [0.16, 0.24, 0.45, 0.85, 1.0, 0.55, 0.42, 0.06];
    tube(l, &p, &|u| r * w[(u * 7.0).round() as usize], 12, c);
}

/// The slab: broken road on a hull of ribs, hung on cables. Its upper front edge is a bright wet line.
pub fn slab(l: &mut Tris) {
    let dark = stuff(0.16, 0.0, 0.0);
    let half = 1.7;
    // top in setts: rows of stones, a little uneven (never above 0)
    let nx = 46;
    let nz = 8;
    let dx = 2.0 * EDGE / nx as f32;
    for i in 0..nx {
        for k in 0..nz {
            let s = (i * 31 + k * 7) as u32;
            let shift = if k % 2 == 0 { 0.0 } else { dx * 0.5 };
            let x0 = (-EDGE + i as f32 * dx + shift + 0.012).min(EDGE);
            let x1 = (x0 + dx - 0.024).min(EDGE);
            let z0 = -half + k as f32 * (2.0 * half / nz as f32) + 0.012;
            let z1 = z0 + 2.0 * half / nz as f32 - 0.024;
            if x1 - x0 < 0.05 {
                continue;
            }
            let y = -0.045 * hash(s) * hash(s + 5);
            l.block(
                vec3(x0, -0.16, z0),
                vec3(x1, y, z1),
                stuff(
                    0.26 + 0.16 * hash(s + 2),
                    0.0,
                    if k == nz - 1 { 1.0 } else { 0.0 },
                ),
            );
        }
    }
    // kerb in front and at both ends, broken
    let mut x = -EDGE;
    let mut s = 900;
    while x < EDGE - 0.05 {
        let w = (0.55 + 0.7 * hash(s)).min(EDGE - x);
        l.block(
            vec3(x + 0.012, -0.42 - 0.12 * hash(s + 1), half - 0.02),
            vec3(x + w - 0.012, 0.0, half + 0.16 + 0.05 * hash(s + 2)),
            stuff(0.34 + 0.10 * hash(s + 3), 0.0, 1.0),
        );
        x += w;
        s += 7;
    }
    l.block(
        vec3(-EDGE + 0.1, -0.62, -half),
        vec3(EDGE - 0.1, -0.15, half - 0.03),
        dark,
    );
    // under it a keel and ribs, as of a boat, or not of a boat
    let keel = |u: f32| {
        vec3(
            lerp(-EDGE + 0.9, EDGE - 0.9, u),
            -2.55 - 0.45 * (u * std::f32::consts::PI).sin(),
            0.0,
        )
    };
    let spine: Vec<Vec3> = (0..=40).map(|i| keel(i as f32 / 40.0)).collect();
    sinew(l, &spine, 0.24, 4, 5, stuff(0.24, 0.0, 0.0));
    for i in 0..23 {
        let u = (i as f32 + 0.5) / 23.0;
        let k = keel(u);
        let top = lerp(-EDGE + 0.35, EDGE - 0.35, u);
        let broken = hash(i * 5 + 3) < 0.22;
        for z in [1.0f32, -1.0] {
            if broken && z > 0.0 {
                continue;
            }
            let lean = (u - 0.5) * 0.8;
            let p = curve(
                &[
                    vec3(top, -0.5, z * (half - 0.12)),
                    vec3(top - lean * 0.1, -1.3, z * (half + 0.10)),
                    vec3(lerp(top, k.x, 0.6), -2.25, z * half * 0.72),
                    k + vec3(0.0, 0.05, z * 0.10),
                ],
                12,
            );
            tube(
                l,
                &p,
                &|v| 0.075 + 0.045 * (v * std::f32::consts::PI).sin(),
                6,
                stuff(if z > 0.0 { 0.34 } else { 0.15 }, 0.0, 0.0),
            );
        }
    }
    // dead lamps and rags of root hang from it
    for i in 0..15u32 {
        let x = lerp(-EDGE + 0.8, EDGE - 0.8, (i as f32 + hash(i + 40)) / 15.0);
        let z = lerp(-1.0, 1.3, hash(i + 70));
        let long = 0.7 + 2.2 * hash(i + 90);
        let a = vec3(x, -0.55, z);
        let p: Vec<Vec3> = (0..=10)
            .map(|k| {
                let u = k as f32 / 10.0;
                a + vec3(0.10 * (u * 5.0 + i as f32).sin(), -long * u, 0.0)
            })
            .collect();
        tube(
            l,
            &p,
            &|u| 0.022 * (1.15 - u * 0.5),
            4,
            stuff(0.12, 0.25, 0.0),
        );
        if i % 3 == 0 {
            bell(l, p[10], -Vec3::Y, 0.24, stuff(0.24, 0.25, 0.0));
        }
    }
    // four cables hold it, thick as thighs, frayed
    for (i, (x, z)) in [
        (-EDGE + 0.3, -1.55),
        (EDGE - 0.3, -1.55),
        (-EDGE + 1.4, -1.6),
        (EDGE - 1.4, -1.6),
    ]
    .into_iter()
    .enumerate()
    {
        let far = i >= 2;
        let top = vec3(
            x * (if far { 0.72 } else { 1.22 }),
            26.0,
            z - if far { 9.0 } else { 4.0 },
        );
        let p = curve(
            &[
                vec3(x, -2.0, z * 0.8),
                vec3(x, -0.3, z - 0.12),
                vec3(x * 1.01, 1.6, z - 0.2),
                vec3(x, -0.3, z).lerp(top, 0.4),
                top,
            ],
            60,
        );
        sinew(
            l,
            &p,
            if far { 0.09 } else { 0.15 },
            5,
            60 + i as u32,
            stuff(0.20, 0.0, 0.0),
        );
        // where it goes through the road it has grown to it
        for q in 0..7u32 {
            let g = q as f32 / 7.0 * std::f32::consts::TAU;
            let e = vec3(
                x + g.cos() * (0.35 + 0.5 * hash(q + i as u32 * 9)),
                -0.02,
                z + 0.1 + g.sin().abs() * 0.4,
            );
            let p = curve(&[p[14], p[8] + (e - p[8]) * 0.35, e, e - Vec3::Y * 0.3], 10);
            tube(l, &p, &|u| 0.035 * (1.2 - u), 5, stuff(0.18, 0.0, 0.0));
        }
    }
    // lamp posts of the road that still stand on it, at the back and out of the way
    lamp(l, vec3(-6.6, -0.1, -1.45), 3.1, 1.0, 1.0, 3, 0.18);
    lamp(l, vec3(6.9, -0.1, -1.5), 2.4, -1.0, 0.85, 8, 0.18);
}

/// The two platforms: lamp posts lashed together, hung on wire, heads down.
pub fn platforms(l: &mut Tris) {
    for (n, (x, y, h)) in PLATFORMS.into_iter().enumerate() {
        let n = n as u32;
        // planks, their tops at y
        for i in 0..5 {
            let z = -0.95 + i as f32 * 0.42;
            l.block(
                vec3(x - h + 0.10 * hash(i + n * 9), y - 0.10, z),
                vec3(x + h - 0.10 * hash(i + n * 9 + 3), y, z + 0.38),
                stuff(
                    0.30 + 0.12 * hash(i + n * 5),
                    0.0,
                    if i == 4 { 1.0 } else { 0.0 },
                ),
            );
        }
        for i in 0..3 {
            let z = 0.9 - i as f32 * 0.8;
            let p = vec3(x - h - 0.35, y - 0.19, z);
            tube(
                l,
                &[p, vec3(x, y - 0.24, z), vec3(x + h + 0.2, y - 0.18, z)],
                &|_| 0.085,
                7,
                stuff(0.24, 0.0, 0.0),
            );
        }
        for (k, sx) in [(0u32, -1.0f32), (1, 1.0), (2, -0.35), (3, 0.5)] {
            let a = vec3(x + sx * (h - 0.05), y - 0.2, -0.9);
            let s = n * 20 + k;
            if k < 2 {
                let c = curve(
                    &[
                        a,
                        a + vec3(sx * 0.4, -0.25, 0.1),
                        a + vec3(sx * 0.42, -0.75 - 0.3 * hash(s), 0.15),
                    ],
                    8,
                );
                tube(l, &c, &|_| 0.05, 6, stuff(0.24, 0.0, 0.0));
                bell(
                    l,
                    c[8],
                    vec3(0.15 * sx, -1.0, 0.0),
                    0.27,
                    stuff(0.27, 0.0, 0.0),
                );
            }
            let long = 0.6 + 1.1 * hash(s + 7);
            let p: Vec<Vec3> = (0..=8)
                .map(|i| {
                    let u = i as f32 / 8.0;
                    a + vec3(0.06 * (u * 6.0).sin(), -long * u, -0.4)
                })
                .collect();
            tube(l, &p, &|u| 0.016 * (1.2 - u), 4, stuff(0.12, 0.3, 0.0));
        }
        for sx in [-1.0f32, 1.0] {
            let a = vec3(x + sx * (h - 0.1), y - 0.2, -0.75);
            let top = vec3(x * 1.05 + sx * 0.7, y + 24.0, -4.5);
            sinew(
                l,
                &curve(
                    &[
                        a,
                        a.lerp(top, 0.1) + vec3(sx * 0.10, 0.0, 0.0),
                        a.lerp(top, 0.5),
                        top,
                    ],
                    40,
                ),
                0.06,
                3,
                90 + n,
                stuff(0.17, 0.0, 0.0),
            );
        }
    }
}

/// What stands and hangs behind: rows of drowned lamps, ribs of the vault, cables between them.
pub fn behind(l: &mut Tris) {
    for i in 0..22u32 {
        let near = i < 9;
        let z = if near {
            lerp(-9.0, -20.0, hash(i + 5))
        } else {
            lerp(-24.0, -52.0, hash(i + 5))
        };
        let wide = 9.0 + -z * 0.75;
        let mut x = lerp(-wide, wide, (i % 13) as f32 / 12.0 + 0.05 * hash(i + 77));
        // leave the middle for the fight and for what hangs there
        if x.abs() < 11.0 && z > -30.0 {
            x += 9.0 * x.signum();
        }
        let side = if hash(i + 31) < 0.5 { 1.0 } else { -1.0 };
        lamp(
            l,
            vec3(x, WATER - 1.5, z),
            6.5 + 6.0 * hash(i + 12),
            side,
            0.35 + 0.65 * hash(i + 51),
            i + 200,
            0.16,
        );
    }
    // ribs of the vault, far away
    for i in 0..5 {
        let z = -40.0 - 13.0 * i as f32;
        for s in [-1.0f32, 1.0] {
            let p = curve(
                &[
                    vec3(s * 31.0, WATER - 2.0, z),
                    vec3(s * 30.0, 12.0, z),
                    vec3(s * 21.0, 27.0, z),
                    vec3(0.0, 35.0, z),
                ],
                24,
            );
            tube(l, &p, &|u| 2.3 - 0.9 * u, 8, stuff(0.14, 0.0, 0.0));
        }
    }
    // cables across
    for i in 0..7u32 {
        let z = lerp(-6.0, -36.0, hash(i + 300));
        let w = 14.0 - z * 0.8;
        let a = vec3(-w, lerp(9.0, 19.0, hash(i + 310)), z);
        let b = vec3(w, lerp(9.0, 19.0, hash(i + 320)), z - 3.0);
        let s = 1.5 + 5.0 * hash(i + 330);
        sinew(
            l,
            &sag(a, b, s, 50),
            0.05 + 0.10 * hash(i + 340),
            3,
            i * 11,
            stuff(0.12, 0.05, 0.0),
        );
    }
}

/// In front of everything, nearly black: cables and a lamp's hanging head at the edges.
pub fn before(l: &mut Tris) {
    let c = stuff(0.03, 0.0, 0.0);
    sinew(
        l,
        &sag(vec3(-15.0, 3.2, 5.0), vec3(-2.0, 30.0, 4.0), 0.5, 30),
        0.12,
        4,
        21,
        c,
    );
    lamp(l, vec3(-11.2, -7.0, 3.6), 9.0, 1.0, 0.8, 500, 0.03);
}

/// The hanging one: bundles of cable for sinews, hoops for ribs, and a neck far too long, so that the head, a dead lamp,
/// hangs down in front of the chest and just behind the fight. Colour g sways it: the shader swings it round the top.
pub fn giant(l: &mut Tris) {
    let c = |x: f32| stuff(x, 1.0, 0.0);
    let o = GIANT;
    let neck = o + vec3(-0.6, 14.0, 0.0);
    for (i, (x, y)) in [
        (-5.6f32, 13.0f32),
        (5.2, 12.6),
        (-1.6, 14.0),
        (1.2, 14.2),
        (-3.4, 13.8),
        (3.4, 13.5),
    ]
    .into_iter()
    .enumerate()
    {
        let a = o + vec3(x, y, -0.4);
        sinew(
            l,
            &sag(a, a + vec3(x * 0.8, 30.0, -3.0), 0.4, 24),
            0.13,
            3,
            700 + i as u32,
            c(0.08),
        );
    }
    let spine = curve(
        &[
            neck,
            o + vec3(-0.8, 11.5, -1.2),
            o + vec3(-1.2, 7.5, -1.4),
            o + vec3(-0.4, 3.0, -0.6),
            o + vec3(0.3, -6.0, 0.0),
        ],
        44,
    );
    sinew(l, &spine, 0.42, 5, 710, c(0.08));
    for i in 0..16 {
        let p = spine[4 + i * 2];
        tube(
            l,
            &[
                p + vec3(-1.0, 0.1, 0.0),
                p + vec3(0.0, 0.2, 0.3),
                p + vec3(1.0, 0.1, 0.0),
            ],
            &|u| 0.26 * (1.0 - (2.0 * u - 1.0).abs() * 0.85),
            5,
            c(0.08),
        );
    }
    for i in 0..12 {
        let u = i as f32 / 11.0;
        let y = lerp(13.2, 5.2, u);
        let w = 4.0 * (0.62 + 0.62 * (u * 2.6 + 0.4).sin()) * lerp(1.0, 0.72, u);
        let back = spine[(3.0 + 22.0 * u) as usize];
        for s in [-1.0f32, 1.0] {
            let p = curve(
                &[
                    back,
                    vec3(o.x + s * w * 0.75, y + 0.45, o.z - 0.7),
                    vec3(o.x + s * w, y - 0.6, o.z + 0.9),
                    vec3(o.x + s * w * 0.72, y - 1.7, o.z + 2.1),
                    vec3(
                        o.x + s * w * (0.35 + 0.25 * hash(i * 3)),
                        y - 2.2 - 0.7 * hash(i * 3 + 1),
                        o.z + 2.4,
                    ),
                ],
                18,
            );
            tube(l, &p, &|v| 0.21 * (1.12 - v), 6, c(0.08));
        }
    }
    for s in [-1.0f32, 1.0] {
        let sh = o + vec3(s * 5.6, 12.6, 0.0);
        let el = o + vec3(s * 8.9, 8.2 + s, 1.6);
        let wr = o + vec3(s * 6.2 - 0.6, 4.6 - 0.6 * s, 4.2);
        sinew(
            l,
            &curve(
                &[
                    neck + vec3(0.0, -0.4, 0.0),
                    o + vec3(s * 2.8, 14.1, 0.0),
                    sh,
                ],
                14,
            ),
            0.55,
            5,
            720,
            c(0.08),
        );
        sinew(
            l,
            &curve(&[sh, sh.lerp(el, 0.4) + vec3(s * 0.7, 0.3, 0.0), el], 20),
            0.44,
            6,
            730,
            c(0.08),
        );
        sinew(
            l,
            &curve(&[el, el.lerp(wr, 0.4) + vec3(s * 0.5, -0.3, 0.0), wr], 20),
            0.34,
            6,
            740,
            c(0.08),
        );
        for i in 0..5 {
            let k = i as f32 - 2.0;
            let long = 5.2 - 0.6 * k.abs() + if i == 0 { -1.4 } else { 0.0 };
            let a = wr + vec3(k * 0.46, -1.3, 0.2);
            let p = curve(
                &[
                    wr + vec3(k * 0.1, 0.1, 0.0),
                    a,
                    a + vec3(k * 0.62 + s * 0.2, -long * 0.36, 0.75),
                    a + vec3(k * 0.50 - s * 0.35, -long * 0.78, 0.5),
                    a + vec3(k * 0.30 - s * 1.0, -long * 1.20, 0.0),
                ],
                22,
            );
            tube(
                l,
                &p,
                &|u| (0.21 + 0.13 * ((u * 9.4).cos().max(0.0)).powi(3)) * (1.10 - u),
                6,
                c(0.08),
            );
        }
        for i in 0..5u32 {
            let u = i as f32 / 5.0;
            rag(
                l,
                sh.lerp(el, u),
                1.6 + 2.6 * hash(i + 750),
                0.7,
                i + 770 + (s > 0.0) as u32 * 20,
                0.07,
            );
        }
    }
    // the neck comes over and hangs
    let head = vec3(1.0, 6.6, o.z + 4.6);
    let p = curve(
        &[
            neck + vec3(0.0, -0.3, -0.3),
            neck + vec3(0.2, 1.7, 1.6),
            neck + vec3(0.9, 0.9, 3.8),
            head + vec3(-0.35, 3.0, 0.1),
            head + vec3(0.15, 1.2, 0.0),
            head,
        ],
        34,
    );
    sinew(l, &p, 0.40, 5, 860, c(0.08));
    for i in 0..9 {
        let q = p[4 + i * 3];
        tube(
            l,
            &[
                q + vec3(-0.62, 0.0, 0.0),
                q + vec3(0.0, 0.1, 0.35),
                q + vec3(0.62, 0.0, 0.0),
            ],
            &|u| 0.17 * (1.0 - (2.0 * u - 1.0).abs() * 0.8),
            5,
            c(0.08),
        );
    }
    bell(l, head, vec3(0.16, -1.0, 0.42), 2.0, c(0.10));
    // what the glass has become
    for i in 0..13u32 {
        let g = i as f32 / 13.0 * std::f32::consts::TAU;
        let a = head + vec3(0.3 + g.cos() * 1.7, -1.9, 0.7 + g.sin() * 1.3);
        rag(l, a, 0.9 + 2.0 * hash(i + 870), 0.26, i + 880, 0.07);
    }
}
/// A strip of cloth hanging down, ragged and folded.
fn rag(l: &mut Tris, at: Vec3, long: f32, wide: f32, seed: u32, light: f32) {
    let n = 14;
    let first = l.v.len() as i32;
    let g = hash(seed) * std::f32::consts::TAU;
    let across = vec3(g.cos(), 0.0, g.sin() * 0.5);
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let w = wide * (1.0 - u).powf(0.55) * (1.0 - 0.4 * hash(seed * 31 + i)) * 0.5;
        let p = at
            + vec3(
                0.25 * (u * 5.0 + g).sin(),
                -long * u,
                0.2 * (u * 4.0 + g).cos(),
            );
        for (k, s) in [(0, -1.0f32), (1, 0.0), (2, 1.0)] {
            let nrm = (vec3(-across.z, 0.2, across.x) + across * s * 0.8).normalize();
            l.vertex(
                p + across * (w * s) + nrm * if k == 1 { 0.12 * wide } else { 0.0 },
                nrm,
                stuff(light, 1.0 + 0.4 * u, 0.0),
                (long * u, 0.5 + 0.5 * s),
            );
        }
    }
    for i in 0..n as i32 {
        for k in 0..2 {
            let p = first + i * 3 + k;
            l.i.extend([p, p + 3, p + 1, p + 1, p + 3, p + 4]);
        }
    }
}
