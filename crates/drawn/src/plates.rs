//! The painted place: the Hang, a street that was built over and over until its old bottom fell away. What was too good
//! to lose hangs on cables: a piece of the tram viaduct, two cabins of the ropeway. Each plate is laid out in flat
//! shapes, then painted over with some ten thousand brush marks from large to small, then lined here and there.
use crate::brush::{Brush, Canvas, Rgb, fbm, mix, noise, pressed, rgb, smooth};
use crate::figure::HAZE;
use gutterglow_stage::ease::hash;
use gutterglow_stage::fight::EDGE;
use gutterglow_stage::{Vec2, vec2};

/// A painted sheet in the world: middle, size in metres, distance. `flat`: lies on the ground.
#[derive(Clone, Copy)]
pub struct Plate {
    pub name: &'static str,
    pub mid: Vec2,
    pub size: Vec2,
    pub z: f32,
    pub dots: f32,
    pub flat: bool,
}

/// From the back to the front.
pub const PLATES: [Plate; 8] = [
    Plate {
        name: "sky",
        mid: vec2(3.0, 13.0),
        size: vec2(170.0, 72.0),
        z: -70.0,
        dots: 21.0,
        flat: false,
    },
    Plate {
        name: "far",
        mid: vec2(3.0, 6.0),
        size: vec2(124.0, 46.0),
        z: -44.0,
        dots: 30.0,
        flat: false,
    },
    Plate {
        name: "street",
        mid: vec2(3.0, 5.0),
        size: vec2(76.0, 32.0),
        z: -20.0,
        dots: 52.0,
        flat: false,
    },
    Plate {
        name: "ropes",
        mid: vec2(2.0, 5.5),
        size: vec2(56.0, 22.0),
        z: -9.0,
        dots: 62.0,
        flat: false,
    },
    Plate {
        name: "cabin",
        mid: vec2(0.0, 1.2),
        size: vec2(4.4, 9.6),
        z: -0.1,
        dots: 150.0,
        flat: false,
    },
    Plate {
        name: "deck",
        mid: vec2(0.0, 0.0),
        size: vec2(17.2, 3.4),
        z: 0.0,
        dots: 120.0,
        flat: true,
    },
    Plate {
        name: "girder",
        mid: vec2(0.0, -2.0),
        size: vec2(18.6, 4.4),
        z: 1.7,
        dots: 120.0,
        flat: false,
    },
    Plate {
        name: "front",
        mid: vec2(0.0, 3.0),
        size: vec2(46.0, 16.0),
        z: 4.6,
        dots: 60.0,
        flat: false,
    },
];

struct Sheet {
    p: Plate,
    c: Canvas,
}

impl Sheet {
    fn new(p: Plate) -> Self {
        let s = p.size * p.dots;
        Self {
            p,
            c: Canvas::new(s.x as usize, s.y as usize),
        }
    }
    fn at(&self, x: f32, y: f32) -> Vec2 {
        let d = vec2(x, y) - self.p.mid;
        vec2(d.x + self.p.size.x * 0.5, self.p.size.y * 0.5 - d.y) * self.p.dots
    }
    /// A flat shape in metres, its colour by height.
    fn shape(&mut self, p: &[(f32, f32)], c: impl Fn(f32) -> Rgb) {
        let l: Vec<Vec2> = p.iter().map(|p| self.at(p.0, p.1)).collect();
        let (m, d, h) = (self.p.mid.y, self.p.dots, self.p.size.y * 0.5);
        self.c.fill(&[l], 1.0, |_, y| c(m + h - y / d));
    }
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: impl Fn(f32) -> Rgb) {
        // nothing in this town is quite straight
        let j = |k: f32| {
            (noise(x0 * 7.1 + k * 3.3, y0 * 5.3 + k, 9) - 0.5) * 0.03 * (x1 - x0).abs().min(6.0)
        };
        self.shape(
            &[
                (x0 + j(1.0), y0),
                (x1 + j(2.0), y0),
                (x1 + j(3.0), y1 + j(4.0)),
                (x0 + j(5.0), y1 + j(6.0)),
            ],
            c,
        );
    }
    /// A brush line in metres.
    fn line(&mut self, p: &[(f32, f32)], w: f32, c: Rgb, dry: f32, a: f32, seed: u32) {
        let mut l = vec![self.at(p[0].0, p[0].1)];
        for q in p.windows(2) {
            let (a, b) = (self.at(q[0].0, q[0].1), self.at(q[1].0, q[1].1));
            l.extend((1..=5).map(|i| a.lerp(b, i as f32 / 5.0)));
        }
        let r = (w * self.p.dots * 0.5).max(0.7);
        self.c.stroke(
            &pressed(&l, r, 0.08, 0.15, seed),
            Brush {
                dry,
                fade: dry,
                rough: 0.3,
                seed,
            },
            a,
            c,
        );
    }
    /// A hanging rope.
    fn rope(&mut self, a: (f32, f32), b: (f32, f32), sag: f32, w: f32, c: Rgb, seed: u32) {
        let p: Vec<_> = (0..=16)
            .map(|i| i as f32 / 16.0)
            .map(|t| {
                (
                    a.0 + (b.0 - a.0) * t,
                    a.1 + (b.1 - a.1) * t - sag * 4.0 * t * (1.0 - t),
                )
            })
            .collect();
        let l: Vec<(Vec2, f32)> = p
            .iter()
            .enumerate()
            .map(|(i, p)| {
                (
                    self.at(p.0, p.1),
                    (w * self.p.dots * 0.5 * (0.8 + 0.4 * hash(seed + i as u32))).max(0.7),
                )
            })
            .collect();
        self.c.stroke(
            &l,
            Brush {
                dry: 0.0,
                fade: 0.0,
                rough: 0.2,
                seed,
            },
            1.0,
            c,
        );
    }
}

fn jitter(c: Rgb, a: f32, s: u32) -> Rgb {
    let v = 1.0 + (hash(s) - 0.5) * a;
    let t = (hash(s + 1) - 0.5) * a * 0.35;
    [c[0] * v + t, c[1] * v, c[2] * v - t]
}

/// Paints a layout again with brush marks. `way`: direction of the hand at a place, in pixels.
fn brushed(l: &Canvas, sizes: &[f32], way: impl Fn(Vec2) -> Vec2, var: f32, seed: u32) -> Canvas {
    let mut o = Canvas::new(l.w, l.h);
    let look = |p: Vec2| -> [f32; 4] {
        let x = p.x.clamp(0.0, l.w as f32 - 1.0) as usize;
        let y = p.y.clamp(0.0, l.h as f32 - 1.0) as usize;
        l.px[y * l.w + x]
    };
    let mut n = seed;
    for (level, s) in sizes.iter().enumerate() {
        let step = s * 1.15;
        let (nx, ny) = (
            (l.w as f32 / step) as u32 + 2,
            (l.h as f32 / step) as u32 + 2,
        );
        let mut order: Vec<u32> = (0..nx * ny).collect();
        order.sort_by_key(|i| (hash(i * 3 + seed + level as u32) * 1e6) as u32);
        for i in order {
            n = n.wrapping_add(11);
            let p = vec2((i % nx) as f32 + hash(n), (i / nx) as f32 + hash(n + 1)) * step;
            let c = look(p);
            if c[3] < 0.35 {
                continue;
            }
            let c = [c[0] / c[3], c[1] / c[3], c[2] / c[3]];
            if level > 0 {
                // small brushes only where the large one was not good enough
                let (x, y) = ((p.x as usize).min(o.w - 1), (p.y as usize).min(o.h - 1));
                let h = o.px[y * o.w + x];
                let d = (0..3).map(|k| (h[k] - c[k]).abs()).sum::<f32>();
                if d < 0.10 && hash(n + 2) > 0.10 {
                    continue;
                }
            }
            let d = way(p).normalize_or(vec2(1.0, 0.0));
            let d = Vec2::from_angle((hash(n + 3) - 0.5) * 0.5).rotate(d);
            // go on along the stroke while the colour below stays the same
            let far = |sg: f32| {
                let mut t = 0.0;
                while t < s * 3.2 {
                    let q = look(p + d * sg * (t + s * 0.5));
                    let e = (0..3).map(|k| (q[k] - c[k] * q[3]).abs()).sum::<f32>();
                    if q[3] < 0.5 || e > 0.11 {
                        break;
                    }
                    t += s * 0.5;
                }
                t
            };
            let (a, b) = (p - d * far(-1.0), p + d * (far(1.0) + s * 0.3));
            let bend = vec2(-d.y, d.x) * (hash(n + 4) - 0.5) * s * 0.5;
            let r = s * (0.45 + 0.25 * hash(n + 5));
            let st = [(a, r * 0.8), (a.lerp(b, 0.5) + bend, r), (b, r * 0.7)];
            o.stroke(
                &st,
                Brush {
                    dry: 0.10,
                    fade: 0.38,
                    rough: 0.35,
                    seed: n,
                },
                0.92,
                jitter(c, var, n + 6),
            );
        }
    }
    // the edge of the layout, but frayed as a brush leaves it
    for y in 0..o.h {
        for x in 0..o.w {
            let p = vec2(x as f32, y as f32);
            let k = sizes[sizes.len() - 1] * 0.24;
            let q = vec2(
                noise(p.x / 9.0, p.y / 9.0, 5) - 0.5,
                noise(p.x / 9.0, p.y / 9.0, 6) - 0.5,
            ) * k
                * 2.0;
            let a = look(p + q)[3];
            let v = &mut o.px[y * l.w + x];
            // unpainted spots show the first wash
            let w = if look(p)[3] > 0.3 {
                look(p)
            } else {
                look(p + q)
            };
            let w = if w[3] > 0.01 {
                [w[0] / w[3], w[1] / w[3], w[2] / w[3]]
            } else {
                [v[0], v[1], v[2]]
            };
            let u = 1.0 - v[3];
            for i in 0..3 {
                v[i] = (v[i] + w[i] * u) * a;
            }
            v[3] = a;
        }
    }
    o
}

const PLUM: Rgb = rgb(0x3b3244);
const NIGHT: Rgb = rgb(0x231d2b);
const RUST: Rgb = rgb(0x6b4136);
const MOSS: Rgb = rgb(0x4c5650);
const OCHRE: Rgb = rgb(0xc99a55);

fn sky(p: Plate) -> Canvas {
    let mut s = Sheet::new(p);
    let (w, h) = (s.c.w, s.c.h);
    let sun = s.at(-9.0, 9.0);
    for y in 0..h {
        for x in 0..w {
            let q = vec2(x as f32, y as f32) / p.dots;
            let up = p.mid.y + p.size.y * 0.5 - q.y;
            let cloud = fbm(q.x / 15.0 + 0.6 * noise(q.y / 6.0, 3.0, 4), q.y / 4.6, 12);
            let t = smooth(2.0, 34.0, up + (cloud - 0.5) * 22.0);
            let mut c = mix(rgb(0xb3a390), rgb(0x887a80), smooth(0.0, 0.55, t));
            c = mix(c, rgb(0x4a4052), smooth(0.45, 1.0, t));
            // torn edges of the clouds take the light
            let e = 1.0 - ((cloud - 0.55) * 14.0).abs().min(1.0);
            c = mix(c, rgb(0xc4b195), e * 0.35 * (1.0 - t));
            let d = (vec2(x as f32, y as f32) - sun).length() / p.dots;
            c = mix(c, rgb(0xd9c093), 0.55 * smooth(16.0, 3.0, d));
            c = mix(
                c,
                rgb(0xecd9ad),
                smooth(3.7, 3.4, d) * smooth(0.25, 0.6, cloud + 0.18),
            );
            c = mix(c, HAZE, smooth(4.0, -10.0, up));
            s.c.px[y * w + x] = [c[0], c[1], c[2], 1.0];
        }
    }
    let sun = sun / p.dots;
    let d = p.dots;
    brushed(
        &s.c,
        &[46.0, 24.0, 12.0],
        |q| {
            let e = q / d - sun;
            let r = smooth(14.0, 4.0, e.length());
            vec2(1.0, 0.25 * (noise(q.x / 260.0, q.y / 200.0, 8) - 0.5)) * (1.0 - r)
                + e.perp().normalize_or_zero() * r
        },
        0.10,
        1,
    )
}

/// One house: front, roof with what stands on it, windows as marks.
#[allow(clippy::too_many_arguments)]
fn house(s: &mut Sheet, x: f32, w: f32, top: f32, c: Rgb, fog: (f32, f32), detail: f32, seed: u32) {
    let h = |k: u32| hash(seed * 23 + k);
    let c = mix(c, [RUST, MOSS, PLUM, HAZE][(h(0) * 3.99) as usize], 0.20);
    let mist = move |c: Rgb| move |y: f32| mix(c, HAZE, smooth(fog.1, fog.0, y));
    let low = s.p.mid.y - s.p.size.y * 0.5;
    let deep = mix(c, NIGHT, 0.45);
    let pale = mix(c, rgb(0xc9b79a), 0.30);
    // the side that takes light
    s.rect(x, low, x + w, top, mist(c));
    s.rect(x, low, x + w * (0.16 + 0.2 * h(1)), top, mist(pale));
    s.rect(x + w * 0.8, low, x + w, top, mist(mix(c, NIGHT, 0.25)));
    let roof = (h(2) * 5.0) as u32;
    // far away a mast is only a scratch
    match if detail < 0.1 && roof == 3 { 4 } else { roof } {
        0 => {
            // water tank on legs
            let (a, b, r) = (x + w * 0.5, top + w * 0.22, w * 0.2);
            for k in [-0.8, 0.0, 0.8] {
                s.line(
                    &[(a + r * k, top), (a + r * k * 0.9, b)],
                    w * 0.05,
                    deep,
                    0.0,
                    1.0,
                    seed,
                );
            }
            s.rect(a - r, b, a + r, b + r * 1.5, mist(deep));
            s.shape(
                &[
                    (a - r * 1.15, b + r * 1.45),
                    (a + r * 1.15, b + r * 1.45),
                    (a, b + r * 2.2),
                ],
                mist(mix(deep, RUST, 0.4)),
            );
        }
        1 => {
            // gable
            s.shape(
                &[
                    (x - 0.1 * w, top),
                    (x + w * 1.08, top),
                    (x + w * 0.6, top + w * 0.42),
                ],
                mist(deep),
            );
        }
        2 => {
            // chimneys
            for k in 0..3 {
                let a = x + w * (0.15 + 0.3 * k as f32 + 0.1 * h(20 + k));
                s.rect(
                    a,
                    top,
                    a + w * 0.09,
                    top + w * (0.2 + 0.4 * h(30 + k)),
                    mist(deep),
                );
            }
        }
        3 => {
            // a stair head, a mast with wires
            s.rect(
                x + w * 0.1,
                top,
                x + w * 0.55,
                top + w * 0.22,
                mist(mix(c, deep, 0.6)),
            );
            s.line(
                &[(x + w * 0.75, top), (x + w * 0.76, top + w * 0.9)],
                w * 0.02,
                deep,
                0.0,
                1.0,
                seed,
            );
            for k in 0..3 {
                let y = top + w * (0.5 + 0.13 * k as f32);
                s.line(
                    &[(x + w * 0.63, y), (x + w * 0.89, y + 0.02)],
                    w * 0.015,
                    deep,
                    0.0,
                    1.0,
                    seed,
                );
            }
        }
        _ => {
            // one more storey, set back, patched with sheet iron
            s.rect(
                x + w * 0.15,
                top,
                x + w * 0.8,
                top + w * 0.3,
                mist(mix(c, RUST, 0.35)),
            );
            s.rect(
                x + w * 0.1,
                top + w * 0.28,
                x + w * 0.86,
                top + w * 0.33,
                mist(deep),
            );
        }
    }
    if detail < 0.1 {
        return;
    }
    let (sx, sy) = (1.25, 2.0);
    let (nx, ny) = ((w / sx) as u32, 14);
    for j in 0..ny {
        let y = top - 1.3 - j as f32 * sy;
        if y < fog.0 {
            break;
        }
        let f = smooth(fog.1, fog.0, y);
        for i in 0..nx {
            let k = seed * 97 + j * 31 + i;
            if hash(k) > 0.80 {
                continue;
            }
            let a = x + (i as f32 + 0.5) * w / nx as f32 + 0.1 * (hash(k + 5) - 0.5);
            let lit = hash(k + 1) > 0.93;
            let g = if lit {
                mix(OCHRE, HAZE, 0.15)
            } else {
                mix(c, NIGHT, 0.55)
            };
            let g = mix(g, HAZE, f);
            s.line(&[(a, y + 0.95), (a + 0.02, y)], 0.52, g, 0.12, 0.9, k);
            s.line(
                &[(a - 0.34, y - 0.06), (a + 0.36, y - 0.04)],
                0.09,
                mix(pale, HAZE, f),
                0.2,
                0.8,
                k + 1,
            );
        }
        if hash(seed + j * 7) > 0.8 {
            // a balcony of pipes, washing on it
            let g = mix(deep, HAZE, f);
            s.line(
                &[(x + w * 0.1, y - 0.2), (x + w * 0.92, y - 0.24)],
                0.12,
                g,
                0.1,
                1.0,
                seed + j,
            );
            s.line(
                &[(x + w * 0.1, y + 0.55), (x + w * 0.92, y + 0.5)],
                0.05,
                g,
                0.1,
                1.0,
                seed + j + 1,
            );
        }
    }
}

fn far(p: Plate) -> Canvas {
    let mut s = Sheet::new(p);
    for (row, base, c, fog) in [
        (0u32, 11.0, rgb(0x8f8285), (-2.0, 13.0)),
        (1, 6.5, rgb(0x786c75), (-6.0, 9.0)),
    ] {
        let mut x = p.mid.x - p.size.x * 0.5 - 2.0;
        let mut i = row * 100 + 3;
        while x < p.mid.x + p.size.x * 0.5 {
            let w = 3.5 + 6.0 * hash(i);
            // the street opens in the middle, where the light comes from
            let gap = smooth(3.0, 34.0, (x + w * 0.5 + 8.0).abs());
            let top = base - 6.0 + 13.0 * gap + 6.0 * (hash(i + 1) - 0.4);
            house(&mut s, x, w, top, jitter(c, 0.10, i), fog, 0.0, i);
            x += w * (0.75 + 0.35 * hash(i + 2));
            i += 5;
        }
    }
    // a gasholder's ring and a stack that smokes
    let c = rgb(0x716571);
    for k in 0..9 {
        let x = 20.0 + 1.7 * k as f32;
        s.line(&[(x, -2.0), (x, 15.0)], 0.28, c, 0.0, 1.0, k);
        if k < 8 {
            s.line(&[(x, 6.0), (x + 1.7, 10.0)], 0.13, c, 0.0, 1.0, k + 20);
            s.line(&[(x + 1.7, 6.0), (x, 10.0)], 0.13, c, 0.0, 1.0, k + 40);
        }
    }
    for y in [6.0, 10.0, 15.0] {
        s.line(
            &[(19.7, y), (27.0, y + 0.25), (34.0, y)],
            0.4,
            c,
            0.0,
            1.0,
            y as u32,
        );
    }
    s.shape(
        &[(-27.6, -4.0), (-24.4, -4.0), (-25.0, 19.0), (-26.8, 19.0)],
        |y| mix(c, HAZE, smooth(9.0, -4.0, y)),
    );
    s.rect(-27.1, 18.2, -24.7, 19.0, |_| rgb(0x5f5462));
    let mut o = brushed(
        &s.c,
        &[30.0, 15.0, 8.0],
        |q| {
            if noise(q.x / 90.0, q.y / 90.0, 3) > 0.35 {
                vec2(0.06, 1.0)
            } else {
                vec2(1.0, 0.05)
            }
        },
        0.09,
        2,
    );
    std::mem::swap(&mut s.c, &mut o);
    for i in 0..26 {
        let t = i as f32 / 26.0;
        let (x, y) = (
            -25.9 + 9.0 * t.powf(1.3) + 0.8 * hash(i),
            19.4 + 5.0 * t.powf(0.7),
        );
        let r = 0.7 + 2.2 * t;
        s.line(
            &[(x - r, y - 0.3 * r), (x, y + 0.35 * r), (x + r, y)],
            r * 1.1,
            mix(rgb(0x6d6169), HAZE, t),
            0.32,
            0.65 * (1.0 - t),
            i + 600,
        );
    }
    s.c
}

fn street(p: Plate) -> Canvas {
    let mut s = Sheet::new(p);
    let c = rgb(0x5d5160);
    let fog = (-4.5, 9.5);
    let mut i = 11;
    for side in [-1.0f32, 1.0] {
        let mut x = 6.5;
        while x < 44.0 {
            let w = 4.5 + 5.0 * hash(i);
            let top = 7.0 + 0.55 * (x - 6.0) + 7.0 * (hash(i + 1) - 0.45);
            let a = if side < 0.0 { -x - w } else { x + 3.0 };
            house(&mut s, a, w, top, jitter(c, 0.14, i), fog, 1.0, i);
            x += w * (0.86 + 0.25 * hash(i + 2));
            i += 7;
        }
    }
    // the rest of the viaduct crosses behind, broken off where our piece is missing
    let v = |y: f32| mix(rgb(0x564a58), HAZE, smooth(1.5, -7.0, y));
    for (x0, x1) in [(-36.0f32, -7.5f32), (13.5, 42.0)] {
        s.rect(x0, 0.6, x1, 2.6, v);
        s.rect(x0, 2.5, x1, 2.85, |_| rgb(0x897b78));
        let mut x = x0 + 1.0;
        while x < x1 - 1.0 {
            s.rect(x, -12.0, x + 1.5, 0.8, v);
            // arch
            let mut a = vec![(x + 1.4, 0.8)];
            for k in 0..=8 {
                let t = k as f32 / 8.0 * std::f32::consts::PI;
                a.push((x + 4.0 - 2.6 * t.cos(), -2.2 + 2.5 * t.sin()));
            }
            a.push((x + 6.6, 0.8));
            s.shape(&a, v);
            x += 5.2;
        }
    }
    let mut o = brushed(
        &s.c,
        &[26.0, 14.0, 7.0],
        |q| {
            if noise(q.x / 70.0, q.y / 70.0, 3) > 0.3 {
                vec2(0.05, 1.0)
            } else {
                vec2(1.0, 0.08)
            }
        },
        0.11,
        3,
    );
    std::mem::swap(&mut s.c, &mut o);
    // signs, their colours long washed out
    for (x, y, w, h, c) in [
        (-19.5, 6.6, 1.1, 4.4, rgb(0x7d4a46)),
        (-12.2, 8.4, 2.6, 1.2, rgb(0x5f7470)),
        (17.2, 7.0, 1.2, 4.0, rgb(0x8a6f4a)),
        (24.6, 5.6, 3.2, 1.3, rgb(0x7a4b52)),
    ] {
        s.rect(x, y, x + w, y + h, |_| mix(c, NIGHT, 0.1));
        let up = h > w;
        for k in 0..4 {
            let t = (k as f32 + 0.6) / 4.4;
            let (a, b) = if up {
                (x + w * 0.5, y + h * (1.0 - t))
            } else {
                (x + w * t, y + h * 0.5)
            };
            let r = w.min(h) * 0.26;
            // letters of no language
            for j in 0..3 {
                let q = |i: u32| (hash(k * 17 + j * 5 + i + (x * 3.0) as u32) - 0.5) * 2.0 * r;
                s.line(
                    &[(a + q(0), b + q(1)), (a + q(2), b + q(3))],
                    r * 0.42,
                    rgb(0xc7b594),
                    0.15,
                    0.85,
                    k * 9 + j,
                );
            }
        }
        s.line(
            &[(x, y), (x, y + h), (x + w, y + h)],
            0.07,
            NIGHT,
            0.2,
            0.9,
            k_of(x),
        );
    }
    s.c
}
fn k_of(x: f32) -> u32 {
    (x * 13.0) as i32 as u32
}

fn ropes(p: Plate) -> Canvas {
    let mut s = Sheet::new(p);
    let c = rgb(0x4a4050);
    for (i, (a, b, sag, w)) in [
        ((-27.0, 13.0), (30.0, 9.6), 2.6, 0.13),
        ((-27.0, 12.4), (30.0, 9.0), 2.7, 0.08),
        ((-27.0, 7.2), (-7.0, 13.5), 1.4, 0.06),
        ((9.0, 15.0), (30.0, 5.0), 1.2, 0.06),
        ((-27.0, 9.9), (30.0, 15.0), 3.2, 0.05),
    ]
    .into_iter()
    .enumerate()
    {
        s.rope(a, b, sag, w, c, i as u32);
    }
    // washing between the houses
    for i in 0..15u32 {
        let t = (i as f32 + 0.5) / 15.0;
        let line = |t: f32| (-26.0 + 15.0 * t, 8.6 + 1.0 * t - 1.0 * 4.0 * t * (1.0 - t));
        let (x, y) = line(t);
        let h = |k: u32| hash(i * 7 + k + 80);
        if i % 5 != 4 {
            let (w, l) = (0.32 + 0.25 * h(0), 0.7 + 0.8 * h(1));
            let c = [rgb(0x6d5a5c), rgb(0x5a6467), rgb(0x7d6d5c), rgb(0x57495a)]
                [(h(2) * 3.99) as usize];
            s.shape(
                &[
                    (x - w, y),
                    (x + w, y - 0.05),
                    (x + w * 0.9 - 0.2, y - l),
                    (x - w * 0.2 - 0.15, y - l * 0.86),
                    (x - w * 0.9 - 0.2, y - l * 1.04),
                ],
                |_| c,
            );
        }
    }
    s.rope((-26.0, 8.6), (-11.0, 9.6), 1.0, 0.05, c, 40);
    // a third cabin, far out on the rope
    let (x, y) = (12.5, 8.2);
    s.rect(x - 1.2, y - 1.9, x + 1.2, y - 0.5, |_| rgb(0x5a4a50));
    s.rect(x - 1.35, y - 0.55, x + 1.35, y - 0.35, |_| rgb(0x40364a));
    s.line(&[(x, y - 0.4), (x, y + 0.75)], 0.12, c, 0.0, 1.0, 4);
    for k in 0..3 {
        s.rect(
            x - 1.0 + 0.7 * k as f32,
            y - 1.35,
            x - 0.45 + 0.7 * k as f32,
            y - 0.75,
            |_| rgb(0x9b8a78),
        );
    }
    brushed(&s.c, &[7.0, 4.0], |_| vec2(1.0, 0.1), 0.10, 4)
}

/// A cabin of the ropeway; its roof is the platform (top at y = 0 here, 3.2 m wide).
fn cabin(p: Plate) -> Canvas {
    let mut s = Sheet::new(p);
    let (body, roof) = (rgb(0x5e4a4a), rgb(0x857468));
    let r = 1.6;
    let b = -1.45;
    s.shape(
        &[
            (-1.42, -0.2),
            (1.42, -0.2),
            (1.46, b + 0.25),
            (1.2, b),
            (-1.2, b),
            (-1.46, b + 0.25),
        ],
        |_| body,
    );
    s.rect(-1.42, -0.98, 1.44, -0.86, |_| rgb(0x8a7560));
    s.rect(-1.42, b + 0.05, 1.42, b + 0.28, |_| rgb(0x43363f));
    for k in 0..4 {
        let x = -1.24 + 0.66 * k as f32;
        s.rect(x, -0.82, x + 0.5, -0.34, |y| {
            mix(rgb(0x8f8170), rgb(0xbda77f), smooth(-0.8, -0.35, y))
        });
    }
    s.rect(-r, -0.24, r, 0.0, |_| rgb(0x3a3040));
    s.rect(-r, -0.10, r, 0.01, |_| roof);
    // hanger
    s.shape(
        &[(-0.16, 0.0), (0.16, 0.0), (0.07, 1.3), (-0.07, 1.3)],
        |_| rgb(0x574b58),
    );
    let mut o = brushed(
        &s.c,
        &[24.0, 12.0, 6.0],
        |q| {
            if noise(q.x / 60.0, q.y / 60.0, 3) > 0.5 {
                vec2(0.05, 1.0)
            } else {
                vec2(1.0, 0.03)
            }
        },
        0.13,
        5,
    );
    std::mem::swap(&mut s.c, &mut o);
    for x in [-0.1, 0.1] {
        s.line(
            &[(x, 1.2), (x * 0.6, 3.6), (x * 0.4, 6.0)],
            0.055,
            rgb(0x4d4250),
            0.0,
            1.0,
            4,
        );
    }
    // lines, rust, a number nobody reads
    s.line(
        &[(-1.62, -0.25), (0.0, -0.23), (1.62, -0.25)],
        0.05,
        NIGHT,
        0.1,
        1.0,
        1,
    );
    s.line(
        &[
            (-1.42, -0.25),
            (-1.47, b + 0.25),
            (-1.2, b),
            (1.2, b),
            (1.47, b + 0.25),
            (1.42, -0.25),
        ],
        0.05,
        NIGHT,
        0.1,
        1.0,
        2,
    );
    for k in 0..4 {
        let x = -1.24 + 0.66 * k as f32;
        s.line(
            &[
                (x, -0.34),
                (x, -0.82),
                (x + 0.5, -0.82),
                (x + 0.5, -0.34),
                (x, -0.34),
            ],
            0.045,
            NIGHT,
            0.1,
            1.0,
            30 + k,
        );
        s.line(
            &[(x + 0.12, -0.45), (x + 0.3, -0.75)],
            0.05,
            rgb(0xd8c69f),
            0.3,
            0.7,
            40 + k,
        );
    }
    for k in 0..16 {
        let x = -1.35 + 2.7 * hash(k * 3);
        let l = 0.15 + 0.45 * hash(k * 3 + 1);
        s.line(
            &[
                (x, -0.26 - 0.6 * hash(k)),
                (x + 0.02, -0.3 - 0.6 * hash(k) - l),
            ],
            0.05,
            RUST,
            0.35,
            0.7,
            k + 60,
        );
    }
    // the edge one stands on: a bright worn lip
    s.rope((-r, -0.03), (r, -0.03), 0.0, 0.06, rgb(0xdac7a2), 9);
    s.c
}

fn deck(p: Plate) -> Canvas {
    let mut s = Sheet::new(p);
    let e = EDGE;
    // the two ends are broken, not cut
    let mut l = vec![];
    for k in 0..=12 {
        let y = -1.7 + 3.4 * k as f32 / 12.0;
        l.push((-e - 0.18 * hash(k + 5), y));
    }
    for k in (0..=12).rev() {
        let y = -1.7 + 3.4 * k as f32 / 12.0;
        l.push((e + 0.18 * hash(k + 50), y));
    }
    s.shape(&l, |y| {
        mix(rgb(0x8d7f79), rgb(0x9d8d80), smooth(1.7, -1.7, y))
    });
    // setts, rail by rail
    for j in 0..9 {
        let y = 1.55 - 0.39 * j as f32;
        let mut x = -e + 0.3 * hash(j);
        while x < e - 0.2 {
            let w = 0.45 + 0.35 * hash((x * 91.0) as i32 as u32 + j);
            let k = (x * 37.0) as i32 as u32 + j * 7;
            let c = jitter(
                mix(
                    rgb(0x8d7f79),
                    [rgb(0x77696b), rgb(0xa39382), rgb(0x7f7a75)][(hash(k) * 2.99) as usize],
                    0.75,
                ),
                0.12,
                k,
            );
            s.rect(x + 0.03, y - 0.34, (x + w - 0.03).min(e), y, |_| c);
            x += w;
        }
    }
    let mut o = brushed(
        &s.c,
        &[22.0, 11.0],
        |q| {
            if noise(q.x / 80.0, q.y / 30.0, 3) > 0.25 {
                vec2(1.0, 0.05)
            } else {
                vec2(0.2, 1.0)
            }
        },
        0.12,
        6,
    );
    std::mem::swap(&mut s.c, &mut o);
    for y in [0.75, -0.45] {
        s.line(
            &[(-e - 0.1, y - 0.07), (0.0, y - 0.08), (e + 0.1, y - 0.07)],
            0.12,
            rgb(0x4a4049),
            0.05,
            1.0,
            3,
        );
        s.line(
            &[(-e, y), (0.0, y), (e, y)],
            0.09,
            rgb(0xb9a68c),
            0.1,
            1.0,
            4,
        );
    }
    for k in 0..26 {
        let (x, y) = (-e + 2.0 * e * hash(k * 5), -1.5 + 3.0 * hash(k * 5 + 1));
        let w = 0.3 + 0.9 * hash(k * 5 + 2);
        s.line(
            &[(x, y), (x + w, y + 0.05)],
            0.10,
            if k % 3 == 0 {
                rgb(0xb8a78f)
            } else {
                rgb(0x5a4d56)
            },
            0.45,
            0.6,
            k + 9,
        );
    }
    s.c
}

fn girder(p: Plate) -> Canvas {
    let mut s = Sheet::new(p);
    let e = EDGE;
    let c = rgb(0x4d424d);
    let end = |y: f32, k: u32| 0.25 * hash((y * 40.0) as i32 as u32 + k) - 0.05;
    let mut l = vec![(-e, 0.0), (e, 0.0)];
    for k in 0..6 {
        let y = -0.16 * k as f32;
        l.push((e + end(y, 3), y - 0.05));
    }
    l.push((e - 0.7, -1.12));
    l.push((-e + 0.5, -1.12));
    for k in (0..6).rev() {
        let y = -0.16 * k as f32;
        l.push((-e - end(y, 30), y - 0.05));
    }
    // brick of the parapet above, iron below
    s.shape(&l, |y| mix(rgb(0x6d5650), c, smooth(-0.1, -0.9, y)));
    for j in 0..5 {
        let y = -0.14 - 0.17 * j as f32;
        let mut x = -e + 0.25 * (j % 2) as f32;
        while x < e - 0.3 {
            let k = (x * 53.0) as i32 as u32 + j;
            if hash(k) > 0.35 {
                let b = jitter(mix(rgb(0x7b5b50), rgb(0x54464f), hash(k + 1)), 0.2, k);
                s.rect(x + 0.02, y - 0.14, x + 0.46, y, |_| b);
            }
            x += 0.5;
        }
    }
    let iron = rgb(0x3b3140);
    s.rect(-e + 0.4, -1.42, e - 0.6, -1.12, |_| iron);
    // truss below, bent at one end
    let low = |x: f32| -2.9 + 0.045 * (x + 1.0) * (x + 1.0) * 0.55;
    let n = 12;
    let at = |k: i32| -e + 1.1 + (2.0 * e - 2.4) * k as f32 / n as f32;
    for k in 0..n {
        let (a, b) = (at(k), at(k + 1));
        let q = |x0: f32, y0: f32, x1: f32, y1: f32, w: f32, s: &mut Sheet| {
            let d = vec2(x1 - x0, y1 - y0).normalize().perp() * w * 0.5;
            s.shape(
                &[
                    (x0 + d.x, y0 + d.y),
                    (x1 + d.x, y1 + d.y),
                    (x1 - d.x, y1 - d.y),
                    (x0 - d.x, y0 - d.y),
                ],
                |y| mix(iron, HAZE, 0.30 * smooth(-1.4, -3.2, y)),
            );
        };
        q(a, low(a), b, low(b), 0.2, &mut s);
        q(a, -1.3, a, low(a), 0.13, &mut s);
        if k % 2 == 0 {
            q(a, -1.35, b, low(b), 0.12, &mut s);
        } else {
            q(a, low(a), b, -1.35, 0.12, &mut s);
        }
    }
    let mut o = brushed(
        &s.c,
        &[20.0, 10.0, 6.0],
        |q| {
            if noise(q.x / 60.0, q.y / 40.0, 3) > 0.35 {
                vec2(1.0, 0.04)
            } else {
                vec2(0.05, 1.0)
            }
        },
        0.14,
        7,
    );
    std::mem::swap(&mut s.c, &mut o);
    // things that hang down: roots of cable, bent rails at the ends
    for k in 0..15 {
        let x = -e + 0.6 + 15.0 * hash(k * 3 + 2);
        let y = -1.2 - 1.2 * hash(k);
        let l = 0.5 + 1.3 * hash(k * 3 + 1);
        let b = 0.3 * (hash(k + 70) - 0.5);
        s.line(
            &[(x, y), (x + b, y - l * 0.6), (x + b * 0.4, y - l)],
            0.045,
            iron,
            0.1,
            0.9,
            k,
        );
    }
    for sg in [-1.0, 1.0] {
        let y = -0.12;
        s.line(
            &[
                (sg * (e - 0.3), y),
                (sg * (e + 0.55), y - 0.02),
                (sg * (e + 0.95), y - 0.35),
            ],
            0.09,
            rgb(0x2c2433),
            0.0,
            1.0,
            5,
        );
        for k in 0..4 {
            let y = -0.3 - 0.2 * k as f32;
            s.line(
                &[
                    (sg * (e - 0.1), y),
                    (
                        sg * (e + 0.35 + 0.3 * hash(k)),
                        y - 0.1 + 0.25 * hash(k + 9),
                    ),
                ],
                0.035,
                rgb(0x2c2433),
                0.0,
                1.0,
                k,
            );
        }
    }
    s.line(
        &[(-e, -1.12), (0.0, -1.14), (e - 0.6, -1.12)],
        0.06,
        NIGHT,
        0.1,
        1.0,
        21,
    );
    for k in 0..30 {
        let x = -e + 0.2 + 15.6 * hash(k * 7);
        s.line(
            &[(x, -0.12), (x + 0.03, -0.25 - 0.8 * hash(k * 7 + 1))],
            0.07,
            if k % 2 == 0 { NIGHT } else { RUST },
            0.4,
            0.55,
            k + 40,
        );
    }
    // the lip: the line one must not step over
    s.rope((-e, -0.045), (e, -0.045), 0.0, 0.085, rgb(0xdccaa6), 22);
    s.rope((-e, -0.12), (e, -0.12), 0.0, 0.05, NIGHT, 23);
    s.c
}

fn front(p: Plate) -> Canvas {
    let mut s = Sheet::new(p);
    let c = rgb(0x17121d);
    // cables that carry the slab run up past the camera at both ends; wires low in front
    for (x, l) in [(-10.2, -13.5), (-10.6, -14.6), (10.4, 13.6), (10.8, 14.9)] {
        s.rope((x, -5.0), (l, 11.0), 0.0, 0.16, c, 3);
    }
    s.rope((-23.0, -0.9), (23.0, -1.4), 2.6, 0.10, c, 8);
    // a lamp that has not burnt for years
    // (none on the right: that is where one leaves the picture)
    for sg in [-1.0f32] {
        let x = sg * 16.5;
        s.rect(x - 0.22, -5.0, x + 0.22, 8.0, |_| c);
        s.line(
            &[(x, 7.6), (x - sg * 1.2, 8.6), (x - sg * 2.6, 8.3)],
            0.2,
            c,
            0.0,
            1.0,
            9,
        );
        s.shape(
            &[
                (x - sg * 2.2, 8.4),
                (x - sg * 3.4, 8.2),
                (x - sg * 3.2, 7.7),
                (x - sg * 2.3, 7.8),
            ],
            |_| c,
        );
        for k in 0..5 {
            s.line(
                &[
                    (x - 0.2, 1.0 + k as f32),
                    (x + 0.7, 1.4 + k as f32),
                    (x + 0.2, 0.7 + k as f32),
                ],
                0.07,
                c,
                0.1,
                1.0,
                k,
            );
        }
    }
    brushed(&s.c, &[10.0, 5.0], |_| vec2(0.1, 1.0), 0.12, 8)
}

pub fn paint(p: Plate) -> Canvas {
    let mut c = draw(p);
    if matches!(p.name, "far" | "street") {
        // the lower edge goes under in the haze
        let h = c.h as f32;
        for (i, v) in c.px.iter_mut().enumerate() {
            let y = (i / c.w) as f32 / h;
            let k = smooth(
                1.0,
                0.86,
                y + 0.06 * noise((i % c.w) as f32 / 60.0, y * 12.0, 1),
            );
            v.iter_mut().for_each(|v| *v *= k);
        }
    }
    c
}

fn draw(p: Plate) -> Canvas {
    match p.name {
        "sky" => sky(p),
        "far" => far(p),
        "street" => street(p),
        "ropes" => ropes(p),
        "cabin" => cabin(p),
        "deck" => deck(p),
        "girder" => girder(p),
        _ => front(p),
    }
}

/// A tile of rough paper, 0..1 around a half.
pub fn paper(n: usize) -> Vec<f32> {
    (0..n * n)
        .map(|i| {
            let (x, y) = ((i % n) as f32, (i / n) as f32);
            let w = |x: f32, y: f32| {
                fbm(x / 5.0, y / 4.0, 50) * 0.6 + noise(x / 1.6, y / 1.6, 60) * 0.4
            };
            // blend over the seams
            let (u, v) = (x / n as f32, y / n as f32);
            let m = n as f32;
            let a = w(x, y) * (1.0 - u) + w(x - m, y) * u;
            let b = w(x, y - m) * (1.0 - u) + w(x - m, y - m) * u;
            a * (1.0 - v) + b * v
        })
        .collect()
}
