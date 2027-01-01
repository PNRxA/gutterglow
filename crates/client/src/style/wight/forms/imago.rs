//! Imago: the last moult. The little body hangs like an empty skin; what was in it has come out of the back: four wings of
//! torn membrane, seven metres across, with eyes on them that open one after the other and look at you. They shut like a mouth.
use super::*;
use std::sync::OnceLock;

pub struct Moult;

/// How high the body hangs.
const HIGH: f32 = 1.42;
/// root of the wings, from the chest
const SPAN: [(f32, f32, f32); 2] = [(3.75, -6.0, 62.0), (2.55, -68.0, -12.0)];
const NA: usize = 30;
const NR: usize = 16;

/// Outline of fore (0) and hind (1) wing: how far it goes at a share of its angle, 0 below, 1 above.
fn reach(pair: usize, a: f32) -> f32 {
    let torn = |x: f32| {
        let f = (x * 11.0).fract();
        1.0 - 0.26
            * (1.0 - (f * 2.0 - 1.0).abs()).powf(0.6)
            * (0.25 + 0.75 * hash((x * 11.0) as u32 * 7 + pair as u32))
    };
    let k = if pair == 0 {
        // a hooked tip high up, a long hollow edge below it
        0.44 + 0.56 * smooth(0.18, 0.66, a) - 0.34 * smooth(0.76, 1.0, a)
    } else {
        // tails
        0.60 + 0.55 * (-((a - 0.26) / 0.07).powi(2)).exp()
            + 0.16 * (-((a - 0.66) / 0.08).powi(2)).exp()
            - 0.25 * smooth(0.85, 1.0, a)
    };
    k * torn(a)
}

/// One branch of a wing's veins: places (share of angle, share of reach) and its width.
struct Vein {
    p: Vec<(f32, f32)>,
    w: f32,
}
/// Veins that branch towards the edge: every point joins the nearest one that is already there, as in `build.py`.
fn veins() -> &'static [Vec<Vein>; 2] {
    static V: OnceLock<[Vec<Vein>; 2]> = OnceLock::new();
    V.get_or_init(|| {
        [0usize, 1].map(|pair| {
            let (len, a0, a1) = SPAN[pair];
            let flat = |a: f32, r: f32| {
                let q = (a0 + (a1 - a0) * a).to_radians();
                let d = r * len * reach(pair, a);
                (q.cos() * d, q.sin() * d)
            };
            let mut pts: Vec<(f32, f32)> = vec![(0.5, 0.0)];
            for i in 0..420u32 {
                let q = i * 2 + pair as u32 * 5000;
                pts.push((
                    0.02 + 0.96 * hash(q * 3 + 1),
                    hash(q * 3 + 2).powf(0.6) * 0.97,
                ));
            }
            pts[1..].sort_by(|x, y| {
                let d = |p: &(f32, f32)| {
                    let f = flat(p.0, p.1);
                    f.0.hypot(f.1)
                };
                d(x).total_cmp(&d(y))
            });
            let n = pts.len();
            let (mut par, mut way) = (vec![0usize; n], vec![0.0f32; n]);
            for i in 1..n {
                let p = flat(pts[i].0, pts[i].1);
                let mut best = (f32::MAX, 0);
                for j in 0..i {
                    let q = flat(pts[j].0, pts[j].1);
                    let d = (p.0 - q.0).hypot(p.1 - q.1);
                    let c = d + 0.42 * way[j] + if d > 0.9 { 2.0 } else { 0.0 };
                    if c < best.0 {
                        best = (c, j);
                    }
                }
                let q = flat(pts[best.1].0, pts[best.1].1);
                par[i] = best.1;
                way[i] = way[best.1] + (p.0 - q.0).hypot(p.1 - q.1);
            }
            let mut ends = vec![0.0f32; n];
            for i in (1..n).rev() {
                if ends[i] == 0.0 {
                    ends[i] = 1.0;
                }
                ends[par[i]] += ends[i];
            }
            let mut done = vec![false; n];
            done[0] = true;
            let mut order: Vec<usize> = (1..n).collect();
            order.sort_by(|a, b| way[*b].total_cmp(&way[*a]));
            let mut out = vec![];
            for i in order {
                if done[i] {
                    continue;
                }
                let (mut p, mut k) = (vec![], i);
                let mut w = 0.0f32;
                while !done[k] {
                    done[k] = true;
                    p.push(pts[k]);
                    w = w.max(ends[k]);
                    k = par[k];
                }
                p.push(pts[k]);
                p.reverse();
                if p.len() > 1 {
                    out.push(Vein {
                        p,
                        w: 0.0045 + 0.0046 * w.powf(0.48),
                    });
                }
            }
            out
        })
    })
}

/// A wing at one moment.
struct Wing {
    root: Vec3A,
    side: f32,
    pair: usize,
    /// out of the husk, 0..1
    open: f32,
    /// degrees towards the camera at the root, and more for each metre outwards
    shut: f32,
    bend: f32,
    /// 1: turned down and across in front
    close: f32,
    t: f32,
    beat: f32,
}
impl Wing {
    /// Share of the angle, share of the reach -> place in the fighter's space.
    fn at(&self, a: f32, r: f32) -> Vec3A {
        let (len, a0, a1) = SPAN[self.pair];
        let o = self.open;
        // folded, the fans lie together along the back
        let mid = if self.pair == 0 { 78.0 } else { -80.0 };
        let q = (a0 + (a1 - a0) * a) * o + (mid + 14.0 * (a - 0.5)) * (1.0 - o);
        let q = q
            + self.beat * 7.0 * (self.t * 15.0 - r * 1.4).sin()
            + 2.5 * (self.t * 1.3 + self.pair as f32).sin();
        let q = q.to_radians();
        let d = r * len * reach(self.pair, a) * (0.25 + 0.75 * o);
        let (x, y) = (q.cos() * d, q.sin() * d);
        // what is outside goes round towards the camera, on an arc
        let h = self.shut.to_radians();
        let k = self.bend.to_radians() + 0.05 * self.beat * (self.t * 15.0 - x).sin();
        let (px, pz) = if k.abs() < 0.01 {
            (x * h.cos(), x * h.sin())
        } else {
            (
                ((h + k * x).sin() - h.sin()) / k,
                (h.cos() - (h + k * x).cos()) / k,
            )
        };
        // still creased from the husk; ripples in the air
        let fold = (1.0 - o) * 0.30 + 0.05;
        let z = fold * (a * 21.0 + self.side).sin() * r
            + 0.10 * r * (self.t * 2.2 + r * 4.0 + a * 5.0).sin();
        let flat = self.root + v(px * self.side, y, pz + z);
        if self.close <= 0.0 {
            return flat;
        }
        // shut: a bud, its two halves meeting in front, a little past each other
        let y = if self.pair == 0 {
            -0.35 + 1.72 * a
        } else {
            -1.37 + 1.25 * a
        };
        let y = y * (r * 3.5).min(1.0);
        let past = 0.10
            + 0.9
                * (reach(self.pair, a) / reach(self.pair, a * 0.9 + 0.05) - 1.0).clamp(-0.12, 0.12);
        let th = std::f32::consts::PI - r * (std::f32::consts::PI + past);
        let rr = girth(y)
            + 0.02 * (self.t * 60.0 + y * 3.0).sin() * smooth(0.95, 1.0, self.close)
            + 0.03 * self.side * smooth(0.8, 1.0, r);
        let bud = self.root + v(self.side * th.sin() * rr, y + BUD.1, BUD.0 + th.cos() * rr);
        flat.lerp(bud, self.close)
    }
}

/// The body, the wings, where the eyes look.
fn wings(s: &State, root: Vec3A) -> Vec<Wing> {
    let w = s.wight;
    // glides up, opens wide, shuts round somebody, holds, bursts open
    let wide = s.on(0.05, 0.30) * (1.0 - s.on(0.32, 0.42));
    let close = 0.34 * s.on(0.31, 0.42) + 0.66 * smooth(0.43, 0.495, s.act);
    let close = close * (1.0 - smooth(0.70, 0.765, s.act));
    let over = smooth(0.70, 0.76, s.act) * (1.0 - s.on(0.78, 0.95));
    let held = smooth(0.49, 0.52, s.act) * (1.0 - smooth(0.69, 0.71, s.act));
    let burst = hash((s.t * 1.7) as u32 * 7 + 3);
    let beat = (0.35 + if burst > 0.55 { 0.9 } else { 0.0 }) * (1.0 - close) + 0.35 * held;
    let mut r = vec![];
    for pair in [1usize, 0] {
        for side in [1.0f32, -1.0] {
            let k = w * 1.12 - 0.12 * pair as f32 - if side < 0.0 { 0.06 } else { 0.0 };
            r.push(Wing {
                root: root
                    + v(
                        0.03 * side,
                        if pair == 0 { 0.06 } else { -0.10 },
                        -0.06 - 0.05 * pair as f32,
                    ),
                side,
                pair,
                open: k.clamp(0.0, 1.0).powf(1.3),
                shut: 10.0 * (1.0 - close) - 16.0 * wide - 24.0 * over
                    + 2.0 * close
                    + 1.5 * held * (s.t * 50.0).sin(),
                close,
                bend: 8.0 * (1.0 - close) - 8.0 * wide
                    + if pair == 0 { 64.0 } else { 74.0 } * close,
                t: s.t,
                beat: beat * smooth(0.2, 1.2, s.held),
            });
        }
    }
    r
}
/// Middle of the bud from the root of the wings: in front of it, and below.
const BUD: (f32, f32) = (0.95, -0.22);
/// Half its width at a height.
fn girth(y: f32) -> f32 {
    1.02 * (1.0 - (y / 1.40).powi(2)).max(0.0).powf(0.62) + 0.01
}
/// Lower than the camera's middle while it hunts; behind the other one.
fn hangs(s: &State) -> Vec3A {
    let near = s.on(0.05, 0.30) * (1.0 - s.on(0.82, 1.0));
    let drop = 0.10 * twitch(s.t, 41) * smooth(0.3, 1.0, s.held);
    v(
        0.05 * (s.t * 1.9).sin(),
        HIGH - 0.06 * s.on(0.31, 0.44) * (1.0 - s.on(0.70, 0.84))
            + 0.13 * (s.t * 2.3).sin()
            + 0.05 * (s.t * 5.1).sin()
            + drop,
        -0.95 * near,
    )
}

impl Form for Moult {
    fn shape(&self, s: &State) -> Shape {
        Shape {
            arm: [1.35; 2],
            fore: [1.45; 2],
            finger: [2.3; 2],
            neck: 1.3,
            thin: 0.76,
            cloth: 1.25,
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
        let o = hangs(s);
        let swing = 0.08 * (s.t * 2.3 - 0.9).sin() + 0.05 * twitch(s.t, 8);
        let front = v(0.45, 0.0, 1.0).normalize();
        // hung by the shoulder blades
        d.trunk(
            [
                o + v(0.02 + swing, 0.0, -0.02),
                o + v(0.01 + swing * 0.7, 0.10, -0.01),
                o + v(0.0, 0.24, -0.03),
                o + v(0.0, 0.48, 0.02),
                o + v(0.03, 0.47, 0.17),
            ],
            [front, front],
            0.80,
            0.8,
        );
        let roll = 16.0 * (s.t * 1.1).sin() + 26.0 * twitch(s.t, 9);
        let look = (front + v(0.1, -0.85, 0.0)).normalize();
        let up = axis(look, roll) * (front * 0.7 + Vec3A::Y);
        d.head(o + v(0.03, 0.47, 0.17), look, up, 0.95);
        for (n, g, k) in [("r", 1.0f32, 0u32), ("l", -1.0, 1)] {
            // `front` is to the camera, so right and left lie along x
            let out = v(-g, 0.0, 0.2);
            let w = 0.10 * (s.t * 1.7 + g).sin() + 0.16 * twitch(s.t, 20 + k);
            d.arm(
                n,
                o + out * (0.34 + w) + v(0.0, -0.42, 0.22),
                out * 0.8 - v(0.0, 0.0, 0.8),
                [1.45, 1.75],
                0.52,
            );
            d.hand(
                n,
                v(0.10 * g, -1.0, 0.12),
                v(0.0, 0.1, 1.0),
                Grip {
                    base: 14.0,
                    hook: 26.0,
                    fan: 9.0,
                    long: 3.4,
                    size: 1.0,
                },
            );
            let w = 0.05 * (s.t * 2.3 - 1.6 + g).sin() + 0.05 * twitch(s.t, 30 + k);
            d.leg(
                n,
                o + out * 0.10 + v(swing * 1.8 + w, -0.66 - 0.05 * g, 0.02),
                v(0.2 * g, 0.0, 1.0),
                [1.15, 1.3],
                0.66,
                v(0.08, -1.0, 0.25),
                front,
            );
        }
        // sickles for mandibles
        let bite = 0.5
            + 0.5 * (s.t * 3.1).sin().powi(3)
            + 0.8 * s.on(0.30, 0.44) * (1.0 - s.on(0.46, 0.52));
        let jaw = o + v(0.06, 0.36, 0.36);
        for (n, g) in [("weapon", 1.0f32), ("weapon2", -1.0)] {
            let i = d.i(n);
            let along = v(g * (0.38 + 0.50 * bite), -0.9, 0.35).normalize();
            let side = v(g, 0.3, 0.0);
            // the blade lies in the plane of x and y of the sickle; its edge turns inwards
            let y = (side - along * along.dot(side)).normalize();
            d.b[i] = Affine3A {
                matrix3: Mat3A::from_cols(along, y, along.cross(y)) * 0.92,
                translation: jaw + v(g * 0.10, 0.0, 0.0),
            };
        }
        d.done(b, s.wight);
    }

    fn grow(&self, m: &Model, skin: &Skin, s: &State, g: &mut Growth) {
        let Some(b) = &skin.body else { return };
        let chest = b.bones[m.bone("chest")].translation + v(0.0, 0.14, -0.06);
        let w = s.wight;
        // the split it came out of
        let split: Vec<Vec3A> = (0..=8)
            .map(|i| {
                chest
                    + v(
                        0.02 * (i as f32 * 2.0).sin(),
                        0.22 - 0.055 * i as f32,
                        -0.03,
                    )
            })
            .collect();
        g.thread(&split, &|u| 0.05 * (u * 3.1).sin() * w, 0.9);
        let eye_far = v(0.0, 0.0, 1.0);
        for (wi, q) in wings(s, chest).iter().enumerate() {
            if q.open < 0.02 {
                continue;
            }
            // membrane
            let c = g.color(stuff::SKIN, 1.0);
            let first = g.flesh.v.len() as i32;
            for i in 0..=NA {
                let a = i as f32 / NA as f32;
                for j in 0..=NR {
                    let r = (j as f32 / NR as f32).powf(0.85);
                    let p = q.at(a, r);
                    let (da, dr) = (q.at(a + 0.01, r.max(0.05)) - p, q.at(a, r + 0.02) - p);
                    let n = g.w.matrix3 * da.cross(dr).normalize_or(Vec3A::Z);
                    let at = g.world(p);
                    g.flesh
                        .vertex(at, n.into(), c, (a * 0.998 + wi as f32 * 2.0, r * 0.998));
                }
            }
            let k = NR as i32 + 1;
            for i in 0..NA as i32 {
                for j in 0..NR as i32 {
                    let p = first + i * k + j;
                    g.flesh.i.extend([p, p + k, p + 1, p + 1, p + k, p + k + 1]);
                }
            }
            // ribs of the wing, and the veins between them
            let long = q.open;
            for (i, e) in veins()[q.pair].iter().enumerate() {
                let n = (e.p.len() * 2).clamp(4, 26);
                let pts: Vec<Vec3A> = (0..=n)
                    .map(|k| {
                        let x = k as f32 / n as f32 * (e.p.len() - 1) as f32;
                        let j = (x as usize).min(e.p.len() - 2);
                        let f = x - j as f32;
                        let (a, r) = (
                            e.p[j].0 + (e.p[j + 1].0 - e.p[j].0) * f,
                            e.p[j].1 + (e.p[j + 1].1 - e.p[j].1) * f,
                        );
                        q.at(a, r) + eye_far * 0.018
                    })
                    .collect();
                if e.w > 0.018 {
                    g.tube(
                        &pts,
                        &|u| (e.w * 1.5 * (1.1 - u) + 0.003) * long,
                        5,
                        stuff::LIMB,
                        1.0,
                    );
                }
                let beat = 0.75 + 0.25 * (s.t * 6.0 - i as f32 * 0.4).sin();
                let lit = (0.30 + 20.0 * e.w).min(0.85) * beat * long;
                g.thread(&pts, &|u| e.w * (1.08 - 0.75 * u), lit);
            }
            // eyes
            let places: &[(f32, f32, f32)] = if q.pair == 0 {
                &[
                    (0.56, 0.62, 0.46),
                    (0.28, 0.50, 0.27),
                    (0.80, 0.42, 0.22),
                    (0.66, 0.86, 0.17),
                ]
            } else {
                &[
                    (0.60, 0.58, 0.34),
                    (0.26, 0.40, 0.17),
                    (0.36, 0.80, 0.15),
                    (0.76, 0.70, 0.17),
                ]
            };
            for (i, (a, r, size)) in places.iter().enumerate() {
                let id = (wi * 7 + i) as u32;
                let start = 0.15 + 1.35 * hash(id * 13 + 2);
                let mut lid = smooth(start, start + 0.10, s.held)
                    * (0.55 + 0.45 * smooth(start + 0.3, start + 0.4, s.held));
                // they blink, never together
                let x = (s.t * 0.31 + hash(id + 9)).fract();
                lid *= 1.0 - smooth(0.94, 0.955, x) * (1.0 - smooth(0.975, 0.99, x));
                lid = lid.max(s.on(0.18, 0.3)).min(q.open);
                let c = q.at(*a, *r);
                let (e1, e2) = (q.at(*a, *r + 0.02) - c, q.at(*a + 0.01, *r) - c);
                let n = e1.cross(e2).normalize_or(Vec3A::Z);
                let n = if n.z < 0.0 { -n } else { n };
                let x = (e1 * q.side).normalize_or(Vec3A::X);
                let y = n.cross(x);
                let to = s.aim - c;
                let gaze = (x.dot(to) / 2.6, y.dot(to) / 2.6);
                let (gx, gy) = (gaze.0.clamp(-1.0, 1.0), gaze.1.clamp(-1.0, 1.0));
                let (gx, gy) = (
                    gx + 0.15 * twitch(s.t, id + 60),
                    gy + 0.1 * twitch(s.t, id + 90),
                );
                // lid and gaze travel in the whole part of the texture place
                let pack = |v: f32| ((v.clamp(-1.0, 1.0) * 0.5 + 0.5) * 30.0).round();
                let ou = (lid.clamp(0.0, 1.0) * 30.0).round() + 32.0 * pack(gx);
                let ov = pack(gy);
                // shut, it is no more than a scar
                let r = size * (0.45 + 0.70 * lid.clamp(0.0, 1.0).sqrt());
                let col = g.color(stuff::EYE, 1.0);
                let nn: Vec3 = (g.w.matrix3 * n).into();
                let id: Vec<i32> = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .iter()
                    .map(|(u, t)| {
                        let p = c + (x * *u + y * *t) * r + n * 0.05 + eye_far * 0.02;
                        let at = g.world(p);
                        g.flesh
                            .vertex(at, nn, col, (ou + 0.5 + 0.49 * u, ov + 0.5 + 0.49 * t))
                    })
                    .collect();
                g.flesh.i.extend([id[0], id[1], id[2], id[0], id[2], id[3]]);
            }
        }
        // shut: the seam does not quite hold what is in there
        let shut = smooth(0.48, 0.50, s.act) * (1.0 - smooth(0.70, 0.72, s.act));
        if shut > 0.0 {
            let n = 26;
            let seam: Vec<Vec3A> = (0..=n)
                .map(|i| {
                    let u = i as f32 / n as f32;
                    let x =
                        0.10 * (if i % 2 == 0 { 1.0 } else { -1.0 }) * (0.5 + hash(i as u32 * 7))
                            + 0.05 * jerk(s.t, 24.0, i as u32);
                    {
                        let y = 1.30 - 2.60 * u;
                        chest + v(x * girth(y), y + BUD.1, BUD.0 - 0.06 + girth(y) + 0.06)
                    }
                })
                .collect();
            let k = 0.55 + 0.45 * jerk(s.t, 18.0, 5);
            g.thread(
                &seam,
                &|u| (0.020 + 0.035 * k) * (u * 3.1).sin().max(0.0),
                shut * (0.45 + 0.5 * k),
            );
        }
        // thin arms that were never there, folded out of the same split, limp
        for i in 0..8u32 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let n = (i / 2) as f32;
            let k = smooth(0.25, 1.0, w - 0.05 * n);
            let tw = 0.14 * twitch(s.t, 100 + i) + 0.05 * (s.t * 2.0 + i as f32).sin();
            let from = chest + v(0.05 * side, 0.10 - 0.07 * n, -0.02);
            let el = from
                + v(
                    side * (0.50 - 0.05 * n),
                    0.16 - 0.15 * n + tw,
                    0.12 + 0.05 * n,
                ) * k;
            let wr = el + v(side * (0.16 - 0.03 * n) + tw, -0.52 - 0.07 * n, 0.14) * k;
            g.tube(
                &curve(&[from, from.lerp(el, 0.6) + v(0.0, 0.05, 0.0), el], 7),
                &|u| (0.026 - 0.008 * u) * k,
                6,
                stuff::LIMB,
                0.9,
            );
            g.tube(
                &curve(&[el, el.lerp(wr, 0.4) + v(0.02 * side, 0.0, 0.03), wr], 7),
                &|u| (0.021 - 0.010 * u) * k,
                6,
                stuff::LIMB,
                0.9,
            );
            for f in 0..4 {
                let a = (f as f32 - 1.5) * 0.26 + 0.2 * tw;
                let t = wr + v(a * 0.13, -0.09, 0.03) * k;
                let e = t + v(a * 0.10 - 0.03 * side, -0.14, -0.05) * k;
                g.tube(
                    &curve(&[wr, t, e], 6),
                    &|u| (0.009 - 0.006 * u) * k,
                    5,
                    stuff::LIMB,
                    0.9,
                );
            }
        }
        // what was inside comes out as moths, when the wings open again
        let out = s.act - 0.70;
        if out > 0.0 && s.act < 0.999 {
            let t = out / 0.30;
            for i in 0..130u32 {
                let h = |k: u32| hash(i * 23 + k);
                let late = 0.22 * h(1);
                let x = t - late;
                if x < 0.0 {
                    continue;
                }
                let (a, e) = (h(2) * std::f32::consts::TAU, (h(3) - 0.35) * 2.0);
                let dir = v(a.cos() * 1.5, e, a.sin() * 0.8 + 0.3);
                let far = (1.0 - (-x * 3.2).exp()) * (1.3 + 2.6 * h(4));
                let f = s.t * (7.0 + 4.0 * h(5)) + i as f32;
                let p = chest
                    + v(0.0, -0.3, 0.5)
                    + dir * far
                    + v(f.sin(), (f * 0.8).cos(), 0.0) * 0.12 * (x * 6.0).min(1.0)
                    + v(0.0, x * x * 1.2, 0.0);
                let fade = smooth(0.0, 0.05, x) * (1.0 - smooth(0.55, 0.85, x));
                let size = (0.055 + 0.07 * h(6)) * fade.sqrt();
                let flap = (s.t * 44.0 + i as f32 * 2.0).sin() * 0.9;
                let (rt, up) = (Vec3A::from(g.v.right), Vec3A::from(g.v.up));
                let tilt = axis(Vec3A::Z, 70.0 * (f * 0.5).sin());
                let at = g.world(p);
                let col = Color::from_rgba(
                    g.hue[0],
                    g.hue[1] + 0.03,
                    g.hue[2] * (1.0 + h(7)),
                    0.9 * fade,
                );
                for q in [-1.0f32, 1.0] {
                    let o: Vec3 = (tilt * (rt * q * flap.cos().abs().max(0.2) + up * 0.25)).into();
                    let u: Vec3 = (tilt * up).into();
                    super::super::fx::sprite(
                        g.hot,
                        at + o * size * 0.8,
                        o * size * q,
                        u * size,
                        col,
                        super::super::fx::kind::WING,
                    );
                }
            }
        }
    }
    fn sign(&self) -> f32 {
        0.0
    }
    fn loose(&self) -> f32 {
        0.12
    }
}
