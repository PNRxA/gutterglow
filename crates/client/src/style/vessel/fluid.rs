//! Loose liquid light: drops, jets, sheets and what lies on the deck. All of it follows from the fight's list of
//! blows, so any moment can be drawn for itself; a game would run the same rules forward.
//! Colour channels: red = liquid of fighter 0, green = of fighter 1, blue = nobody's.
use super::stage::{FAR, NEAR};
use crate::kit::Tris;
use godot::builtin::Color;
use gutterglow_stage::ease::{hash, lerp, smooth};
use gutterglow_stage::fight::{EDGE, Kind, PLATFORMS};
use gutterglow_stage::show::{Cast, Frame, Sampling, Show};
use gutterglow_stage::{Vec3, Vec3A, vec3};
use std::f32::consts::TAU;

pub const MAP: (usize, usize) = (640, 236);
const G: f32 = 15.0;

/// One drop on its whole way, in action time.
struct Drop {
    born: f32,
    p: Vec3,
    v: Vec3,
    size: f32,
    who: usize,
    g: f32,
    /// when it meets the deck or a hatch; it lies there and fades
    land: Option<f32>,
    /// ends in the air
    life: f32,
    /// a strand hangs between it and the next one at first
    strand: bool,
}
impl Drop {
    fn at(&self, d: f32) -> Vec3 {
        self.p + self.v * d - Vec3::Y * (0.5 * self.g * d * d)
    }
}

pub struct Fluid {
    drops: Vec<Drop>,
    map: Vec<[f32; 3]>,
}

fn channel(who: usize, k: f32) -> Color {
    let mut c = [0.0; 3];
    c[who.min(2)] = 1.0;
    Color::from_rgba(c[0], c[1], c[2], k)
}

/// Draws soft spots and bands that face the camera.
struct Brush<'a> {
    o: &'a mut Tris,
    right: Vec3,
    see: Vec3,
}
impl Brush<'_> {
    fn frame(&self, a: Vec3, b: Vec3) -> (Vec3, Vec3, f32) {
        let d = b - a;
        let d = d - self.see * d.dot(self.see);
        let l = d.length();
        let x = if l > 1e-4 { d / l } else { self.right };
        (x, x.cross(self.see), l)
    }
    /// A spot stretched from a to b.
    fn spot(&mut self, a: Vec3, b: Vec3, r: f32, c: Color) {
        let (x, y, l) = self.frame(a, b);
        let (m, x, y) = ((a + b) * 0.5, x * (r + l * 0.5), y * r);
        self.o.quad([m - x - y, m + x - y, m + x + y, m - x + y], c);
    }
    /// A band through points with half widths and strengths, soft only at its sides.
    fn band(&mut self, p: &[(Vec3, f32, f32)], who: usize) {
        let mut last: Option<[i32; 2]> = None;
        for i in 0..p.len() {
            let (_, y, _) = self.frame(p[i.saturating_sub(1)].0, p[(i + 1).min(p.len() - 1)].0);
            let (q, r, k) = p[i];
            let c = channel(who, k);
            let now = [
                self.o.vertex(q - y * r, Vec3::Z, c, (0.5, 0.0)),
                self.o.vertex(q + y * r, Vec3::Z, c, (0.5, 1.0)),
            ];
            if let Some(l) = last {
                self.o.i.extend([l[0], l[1], now[1], l[0], now[1], now[0]]);
            }
            last = Some(now);
        }
    }
}

/// Where and when something thrown comes down: on the deck or on a hatch.
fn landing(p: Vec3, v: Vec3, g: f32) -> Option<f32> {
    let solve = |y: f32| {
        let q = v.y * v.y + 2.0 * g * (p.y - y);
        (q > 0.0 && p.y > y).then(|| (v.y + q.sqrt()) / g)
    };
    for (x, y, h) in PLATFORMS {
        if let Some(t) = solve(y) {
            let q = p + v * t;
            if (q.x - x).abs() < h && q.z > -1.2 && q.z < 1.0 {
                return Some(t);
            }
        }
    }
    solve(0.0).filter(|t| {
        let q = p + v * *t;
        q.x.abs() < EDGE && q.z > FAR && q.z < NEAR
    })
}

impl Fluid {
    pub fn new(show: &Show, cast: &Cast) -> Self {
        let mut s = Self {
            drops: vec![],
            map: vec![[0.0; 3]; MAP.0 * MAP.1],
        };
        let mut id = 0u32;
        let mut r = || {
            id += 1;
            hash(id * 3 + 100_000)
        };
        for h in &show.fight.hits {
            for f in [h.victim, h.attacker] {
                let fill = show.fill(f, h.t - 0.01).0;
                let share = if h.kind == Kind::Clash || f == h.victim {
                    1.0
                } else if h.kind == Kind::Smash {
                    0.7
                } else {
                    0.22
                };
                if fill < 0.03 || h.blocked && f == h.victim {
                    continue;
                }
                let n = ((24.0 + 150.0 * h.power * h.power) * (0.25 + fill.min(1.0)) * share)
                    .min(150.0) as usize;
                let away = if f == h.victim {
                    h.dir
                } else {
                    -h.dir * 0.3 + Vec3::Y
                };
                let away = away.normalize_or(Vec3::X);
                let side = vec3(-away.y, away.x, 0.0);
                for i in 0..n {
                    // neighbours fly almost together: strands between them
                    let g = (i / 5) as f32;
                    let a = (hash(g as u32 * 7 + (h.t * 100.0) as u32) - 0.5) * 2.6
                        + (r() - 0.5) * 0.22;
                    let sp = (2.5 + 11.0 * h.power) * (0.10 + 1.10 * r().powf(1.3));
                    let v = (away * a.cos() + side * a.sin()) * sp
                        + vec3(0.0, 1.8 * r(), (r() - 0.45) * 5.5);
                    s.push(Drop {
                        born: h.t + 0.012 * r(),
                        p: h.pos + v * 0.012,
                        v,
                        size: (0.014 + 0.066 * r().powi(5)) * (0.75 + 0.6 * h.power),
                        who: f,
                        g: G,
                        land: None,
                        life: 1.5,
                        strand: i % 5 != 4,
                    });
                }
            }
        }
        // what drips from the cracks, the more the fuller
        for f in 0..2 {
            let m = &cast.models[f];
            let can: Vec<usize> = (0..m.pos.len())
                .filter(|i| m.a0[*i][0] < 2.5 && m.a0[*i][1] < 0.85)
                .collect();
            let mut t = 0.4;
            while t < show.fight.end {
                let fill = show.fill(f, t).0;
                t += lerp(0.26, 0.028, (fill / 1.25).min(1.0)) * (0.5 + r());
                if fill < 0.04 || (f == 0 && t > show.fight.ko.0) {
                    continue;
                }
                let b = show.body(f, show.fight.clock.real(t), Sampling::default());
                let i = can[(r() * can.len() as f32) as usize % can.len()];
                if m.a0[i][1] > fill * 0.95 + 0.05 {
                    continue;
                }
                let skin = cast.rigs[f].skin(&b.bones);
                let mut p = Vec3A::ZERO;
                for k in 0..4 {
                    p += m.weight[i][k]
                        * skin[m.bone[i][k] as usize]
                            .transform_point3a(Vec3A::from_array(m.pos[i]));
                }
                let p: Vec3 = b.world.transform_point3a(p).into();
                s.push(Drop {
                    born: t,
                    p,
                    v: b.vel * 0.75 + vec3((r() - 0.5) * 0.7, 0.0, (r() - 0.5) * 0.7),
                    size: 0.013 + 0.016 * r(),
                    who: f,
                    g: G,
                    land: None,
                    life: 1.5,
                    strand: false,
                });
            }
        }
        // the one who is blown up at the border: all that was in him
        let (t, p) = show.fight.ko;
        for i in 0..260 {
            let a = hash(i / 6 + 60_000) * TAU + r() * 0.14;
            let sp = (4.0 + 24.0 * hash(i / 6 + 61_000).powf(1.3)) * (0.7 + 0.5 * r());
            let v = vec3(a.cos(), a.sin(), (r() - 0.5) * 0.3) * sp * (1.15 - 0.55 * a.cos());
            s.push(Drop {
                born: t + 0.01 * r(),
                p: p + v * 0.02,
                v,
                size: 0.05 + 0.26 * r().powi(4),
                who: 0,
                g: 5.0,
                land: None,
                life: 1.1 + 0.7 * r(),
                strand: i % 6 != 5,
            });
        }
        s
    }

    fn push(&mut self, mut d: Drop) {
        d.land = landing(d.p, d.v, d.g);
        self.drops.push(d);
    }

    /// Everything in the air at this moment, into the field picture.
    pub fn air(&self, f: &Frame, vent: Option<(Vec3, f32)>, o: &mut Tris) {
        let (right, up) = f.eye.axes();
        let t = f.action_t;
        // in slow motion drops hang round
        let run = f.speed.clamp(0.0, 1.0);
        let see = right.cross(up);
        let mut brush = Brush { o, right, see };
        for (i, d) in self.drops.iter().enumerate() {
            let a = t - d.born;
            let end = d.land.unwrap_or(d.life).min(d.life + 1.0);
            if a < 0.0 || a > end {
                continue;
            }
            let out = if d.land.is_some() {
                1.0
            } else {
                1.0 - smooth(d.life * 0.6, d.life, a)
            };
            let (p, q) = (d.at(a), d.at((a - 0.016 * run).max(0.0)));
            let size = d.size * 1.9 * out.sqrt();
            brush.spot(q, p, size, channel(d.who, 0.9));
            for k in 1..4 {
                let o = d.at((a - 0.011 * run * k as f32).max(0.0));
                brush.spot(o, o, size * (0.85 - 0.2 * k as f32), channel(d.who, 0.6));
            }
            if d.strand && a < 0.42 {
                let n = &self.drops[(i + 1).min(self.drops.len() - 1)];
                let e = n.at((t - n.born).max(0.0));
                let l = e.distance(p);
                let k = (1.0 - a / 0.42) * (1.0 - l / 1.7);
                if k > 0.0 {
                    // thin in the middle, about to tear
                    let m = (p + e) * 0.5 - Vec3::Y * 0.12 * l;
                    let w = size * 0.8;
                    brush.band(
                        &[(p, w, 0.55 * k), (m, w * 0.55, 0.42 * k), (e, w, 0.55 * k)],
                        d.who,
                    );
                }
            }
        }
        // ---- motes: living drops with a tail; pulled long when somebody draws them in
        for m in &f.motes {
            let who = m.from.unwrap_or(2);
            let v = m.vel.clamp_length_max(26.0);
            let s = m.size * 1.45;
            let ph = m.id as f32 * 2.1;
            brush.spot(m.pos - v * 0.012, m.pos, s, channel(who, 1.1));
            for k in 0..3 {
                let a = f.t * (3.1 + k as f32) + ph + k as f32 * 2.1;
                let o = (right * a.cos() + up * (a * 1.3).sin()) * s * 0.55;
                brush.spot(m.pos + o, m.pos + o, s * 0.6, channel(who, 0.6));
            }
            let long = 0.055 + 0.075 * m.pull;
            let line: Vec<(Vec3, f32, f32)> = (0..=7)
                .map(|k| {
                    let u = k as f32 / 7.0;
                    let w = up * ((f.t * 17.0 + u * 7.0 + ph).sin() * 0.05 * u);
                    (
                        m.pos - v * (long * u) + w,
                        s * lerp(0.95, 0.22, u.powf(0.6)),
                        0.75 * (1.0 - u * u),
                    )
                })
                .collect();
            brush.band(&line, who);
        }
        // ---- blows: jets that shoot out and tear off, still moving a little while the world stands
        for h in &f.hits {
            let a = h.action_age + 0.10 * h.age.min(h.hit.stop) / h.hit.stop.max(0.01) * 0.5;
            let pw = h.hit.power;
            if a > 0.5 || h.hit.blocked {
                continue;
            }
            let vic = &f.fighters[h.hit.victim];
            let big = h.hit.kind == Kind::Smash;
            let owners: &[usize] = if h.hit.kind == Kind::Clash || big {
                &[0, 1]
            } else {
                &[h.hit.victim]
            };
            for who in owners {
                let wet = if big || h.hit.kind == Kind::Clash {
                    1.0
                } else {
                    smooth(0.0, 0.3, vic.fill + 0.12)
                };
                let n = 8 + (pw * 9.0) as u32;
                let base = if *who == h.hit.victim {
                    h.hit.dir
                } else {
                    -h.hit.dir
                };
                let base = base.y.atan2(base.x);
                let mut before: Option<(Vec3, Vec3, f32)> = None;
                for i in 0..=n {
                    let k = |j: u32| {
                        hash((h.hit.t * 1000.0) as u32 * 31 + (i % n) * 17 + j + *who as u32 * 501)
                    };
                    // fingers of a crown, at uneven angles, longest where the blow went
                    let off = ((i as f32 + 0.9 * k(1)) / n as f32 - 0.5) * lerp(4.6, 3.4, pw);
                    let long = 0.25 + 0.75 * (off * 0.6).cos().max(0.0).powi(2);
                    let l = (0.60 + 3.0 * pw * pw)
                        * long
                        * (0.40 + 0.9 * k(2))
                        * if !big {
                            1.0
                        } else if *who == 1 {
                            0.62
                        } else {
                            1.35
                        };
                    let dir = right * (base + off).cos() + up * (base + off).sin();
                    let turn = up * dir.dot(right) - right * dir.dot(up);
                    let head = l * (1.0 - (-a * 26.0).exp());
                    let tail = l * (0.08 + 0.94 * smooth(0.0, 0.26, a));
                    if head - tail < 0.02 {
                        before = None;
                        continue;
                    }
                    let r = (0.045 + 0.13 * pw * k(3)) * wet * (1.0 - smooth(0.10, 0.4, a) * 0.6);
                    let p = |u: f32| {
                        let v = u / l;
                        h.hit.pos + dir * u + turn * ((k(4) - 0.5) * 1.1 * v * u)
                            - Vec3::Y * (a * a * 9.0 * v)
                    };
                    let line: Vec<(Vec3, f32, f32)> = (0..=8)
                        .map(|j| {
                            let v = j as f32 / 8.0;
                            // a neck behind the head of each finger
                            let w = lerp(1.7, 0.16, v.powf(0.6))
                                + 0.12 * (v * 14.0 + k(5) * 6.0 + a * 12.0).sin();
                            (
                                p(lerp(tail, head, v)),
                                r * w * (v * 8.0 + 0.15).min(1.0).sqrt(),
                                0.42 * smooth(-0.1, 0.22, v),
                            )
                        })
                        .collect();
                    brush.band(&line, *who);
                    // drops that have already left it
                    for m in 1..=3 {
                        let u = head * (1.0 + 0.10 * m as f32 + 0.35 * a * m as f32);
                        brush.spot(
                            p(u),
                            p(u + 0.05 * l),
                            r * (0.42 - 0.09 * m as f32),
                            channel(*who, 0.85),
                        );
                    }
                    // the skin between two fingers, sagging inwards, soon torn
                    let here = (p(lerp(tail, head, 0.35)), p(lerp(tail, head, 0.62)), r);
                    if let Some(q) = before {
                        let tear = 1.0 - smooth(0.05, 0.15 + 0.12 * k(6), a);
                        for (x, y, g) in [(q.0, here.0, 1.0), (q.1, here.1, 0.75)] {
                            let m = (x + y) * 0.5;
                            let m = m + (h.hit.pos - m) * 0.24;
                            let w = (q.2 + r) * 1.05 * g;
                            let at = |u: f32| {
                                x * ((1.0 - u) * (1.0 - u))
                                    + m * (2.0 * u * (1.0 - u))
                                    + y * (u * u)
                            };
                            let skin: Vec<(Vec3, f32, f32)> = (0..=6)
                                .map(|i| {
                                    let u = i as f32 / 6.0;
                                    let e = (std::f32::consts::PI * u).sin();
                                    (at(u), w * (0.45 + 0.4 * e), 0.40 * tear * e.sqrt())
                                })
                                .collect();
                            brush.band(&skin, *who);
                        }
                    }
                    before = Some(here);
                }
            }
            if big {
                self.wave(&mut brush, h.hit.pos, a);
            }
        }
        // ---- strokes: what is thrown off the weapon
        for r in &f.ribbons {
            let fill = f.fighters[r.fighter].fill;
            // a sheet near the weapon, torn into threads and drops behind it
            for j in 0..10u32 {
                let z = 0.16 + 0.84 * j as f32 / 9.0;
                let line: Vec<(Vec3, f32, f32)> = r
                    .points
                    .iter()
                    .enumerate()
                    .map(|(i, w)| {
                        let born = smooth(
                            0.0,
                            0.30 + 0.25 * hash(j * 3 + 71),
                            i as f32 / r.points.len() as f32,
                        );
                        let k = (1.0 - w.2 / 0.125).max(0.0);
                        let id = |i: u32| hash(i * 7 + j * 131 + r.fighter as u32 * 17);
                        let at = (t - w.2) * 70.0;
                        let n = lerp(
                            id(at as u32),
                            id(at as u32 + 1),
                            smooth(0.0, 1.0, at.fract()),
                        );
                        let gone = (1.0 - k) * 1.2;
                        let a = (0.25 + 0.75 * fill.min(1.0))
                            * smooth(gone - 0.25, gone + 0.25, 0.2 + 0.8 * n)
                            * (0.35 + 0.65 * z);
                        let wide = w.0.distance(w.1) * 0.145;
                        (
                            w.0.lerp(w.1, z),
                            wide * (0.45 + 0.55 * k) * (0.65 + 0.5 * n) * (0.2 + 0.8 * born),
                            0.23 * a * born.sqrt(),
                        )
                    })
                    .collect();
                brush.band(&line, r.fighter);
            }
        }
        // ---- charging: the wet of the deck rises and winds into him
        let b = &f.fighters;
        if b.len() == 2 && b[1].charge > 0.0 {
            let b = &b[1];
            let mid = b.root + vec3(-0.1 * b.facing, 1.1, 0.0);
            for i in 0..50u32 {
                let k = |j: u32| hash(i * 13 + j + 900);
                let clock = t * (1.1 + 1.2 * b.charge) + k(0);
                let u = clock.fract();
                let r = 3.4 * (1.0 - u).powf(1.3) * (0.5 + 0.6 * k(1)) + 0.3;
                let a = k(2) * TAU + u * 3.2 * if i % 2 == 0 { 1.0 } else { 0.6 };
                let p = |r: f32, a: f32| {
                    let q = mid + right * (a.cos() * r) + up * (a.sin() * r * 0.75);
                    vec3(q.x, q.y.max(0.04), q.z)
                };
                let s = (0.021 + 0.055 * k(3).powi(3))
                    * smooth(0.0, 0.15, u)
                    * smooth(1.0, 0.85, u)
                    * smooth(0.0, 0.25, b.charge);
                let line: Vec<(Vec3, f32, f32)> = (0..=6)
                    .map(|j| {
                        let e = j as f32 / 6.0;
                        (
                            p(r + e * (0.12 + 0.75 * u), a - e * 0.42),
                            s * lerp(1.0, 0.25, e),
                            0.9 * (1.0 - e * e),
                        )
                    })
                    .collect();
                brush.band(&line, 1);
                brush.spot(line[0].0, line[0].0, s, channel(1, 0.6));
            }
        }
        // ---- pressure blows off through the pipe on his back
        if let Some((p, k)) = vent {
            for i in 0..9u32 {
                let h = |j: u32| hash(i * 9 + j + 3300);
                // threads that swing about and tear where they are thin
                let line: Vec<(Vec3, f32, f32)> = (0..=16)
                    .map(|j| {
                        let u = j as f32 / 16.0;
                        let past = t - u * 0.55;
                        let sway = (past * (7.0 + 5.0 * h(1)) + h(0) * 6.0).sin();
                        let v = vec3(
                            0.9 * sway + 1.7 * (h(2) - 0.5) - 0.6,
                            5.0 + 2.6 * h(3),
                            0.4 * sway,
                        ) * (0.55 + 0.6 * k);
                        let d = u * 0.62;
                        let q = p + v * d - Vec3::Y * (5.5 * d * d);
                        let knot = 0.5
                            + 0.5
                                * ((past * 23.0 + h(4) * 6.0).sin() * 0.6
                                    + (past * 51.0 + h(5) * 6.0).sin() * 0.4);
                        let r = lerp(0.075, 0.040, u) * (0.45 + 0.9 * knot) * k.sqrt();
                        (
                            q,
                            r,
                            0.75 * smooth(u * 0.95 - 0.25, u * 0.95 + 0.1, knot)
                                * (1.0 - smooth(0.85, 1.0, u)),
                        )
                    })
                    .collect();
                brush.band(&line, 1);
            }
        }
        if let Some((p, a)) = f.blast {
            // the burst itself: thick rays, then the ring of drops takes over
            for i in 0..26u32 {
                let k = |j: u32| hash(i * 11 + j + 7000);
                let th = k(0) * TAU;
                // most of it is thrown back over the stage
                let l = (2.5 + 7.5 * k(1)) * (1.25 - 0.75 * th.cos());
                let head = l * (1.0 - (-a * 9.0).exp());
                let tail = l * smooth(0.0, 0.34, a);
                let dir = right * th.cos() + up * th.sin();
                let r = (0.14 + 0.46 * k(2) * k(2)) * (1.0 - smooth(0.2, 0.7, a) * 0.7);
                if head > tail {
                    let turn = up * dir.dot(right) - right * dir.dot(up);
                    let line: Vec<(Vec3, f32, f32)> = (0..=8)
                        .map(|j| {
                            let v = j as f32 / 8.0;
                            let u = lerp(tail, head, v);
                            (
                                p + dir * u + turn * ((k(3) - 0.5) * 0.9 * u * u / l),
                                r * lerp(1.0, 0.18, v) * (v * 8.0 + 0.15).min(1.0).sqrt(),
                                0.36 * smooth(-0.1, 0.22, v),
                            )
                        })
                        .collect();
                    brush.band(&line, 0);
                }
            }
        }
    }

    /// The smash: a breaker that runs out from the fist. Streaks climb from the deck to a crest that curls over.
    fn wave(&self, brush: &mut Brush, p: Vec3, a: f32) {
        let run = 1.0 - (-a * 6.5).exp();
        let far = 0.8 + 7.4 * run;
        let high = 0.9 + 4.3 * run * (1.0 - 0.5 * smooth(0.12, 0.45, a));
        let old = smooth(0.04, 0.42, a);
        for layer in 0..15u32 {
            let s = layer as f32 / 14.0;
            let k = |j: u32| hash(layer * 23 + j + 5100);
            let wob = |u: f32| {
                ((u * 9.0 - a * 11.0 + k(0) * 6.0).sin() * 0.6
                    + (u * 23.0 + k(1) * 6.0).sin() * 0.4)
                    * (0.05 + 0.10 * old)
            };
            // from the foot, along the deck, up the face, over the lip
            let c = [
                vec3(p.x - 1.3 + far * 0.42 * s, 0.10, 0.0),
                vec3(p.x + far * (0.38 + 0.34 * s), 0.05, 0.0),
                vec3(p.x + far * (0.50 + 0.36 * s), high * (1.30 - 0.95 * s), 0.0),
                vec3(
                    p.x + far * (0.98 + 0.10 * (k(2) - 0.5) - 0.06 * s),
                    high * (0.92 - 0.72 * s),
                    0.0,
                ),
            ];
            let len = 0.80 + 0.20 * k(3);
            let line: Vec<(Vec3, f32, f32)> = (0..=22)
                .map(|i| {
                    let v = i as f32 / 22.0;
                    let u = v * len;
                    let w = 1.0 - u;
                    let q = c[0] * (w * w * w)
                        + c[1] * (3.0 * w * w * u)
                        + c[2] * (3.0 * w * u * u)
                        + c[3] * (u * u * u);
                    let q = q + vec3(0.3, 1.0, 0.0) * (wob(u) * high * 0.55 * u);
                    let q = vec3(q.x, q.y.max(0.07), 0.25);
                    let crest = smooth(0.35, 0.85, v) * (1.0 - smooth(0.93, 1.0, v));
                    let r =
                        high * lerp(0.05, 0.115, crest) * (1.0 - 0.45 * old) * (0.8 + 0.5 * k(4));
                    // it goes thin from the foot upwards
                    let on = smooth(old * 1.25 - 0.35, old * 1.25 + 0.05, v * 0.75 + 0.35 * k(5))
                        * smooth(0.0, 0.12, v);
                    (
                        q,
                        r,
                        on * (0.17 + 0.22 * crest) * (1.0 - smooth(0.24, 0.40, a)),
                    )
                })
                .collect();
            brush.band(&line, 1);
            // spray off the lip
            let e = line[22].0;
            for m in 0..8u32 {
                let j = |n: u32| hash(layer * 41 + m * 7 + n + 5600);
                let q = e + vec3(1.0 + 1.6 * j(0), 0.9 * j(1) - 0.1, 0.0)
                    * (far * 0.055 * (m as f32 + 0.5))
                    - Vec3::Y * (a * a * 5.0);
                if q.y > 0.0 {
                    brush.spot(
                        q,
                        q + vec3(0.22, 0.05, 0.0) * run * j(3),
                        (0.014 + 0.085 * j(2).powi(3)) * (1.0 - 0.6 * old),
                        channel(1, 0.9),
                    );
                }
            }
        }
    }

    /// What lies on the deck, seen from above.
    pub fn floor(&mut self, t: f32) -> &[[f32; 3]] {
        self.map.fill([0.0; 3]);
        let sx = MAP.0 as f32 / (2.0 * EDGE);
        let sy = MAP.1 as f32 / (NEAR - FAR);
        for (i, d) in self.drops.iter().enumerate() {
            let Some(l) = d.land else { continue };
            let a = t - d.born - l;
            let life = 2.2 + 2.2 * hash(i as u32 * 3);
            if a < 0.0 || a > life {
                continue;
            }
            let p = d.at(l);
            if p.y > 0.5 {
                continue;
            }
            let v = d.v - Vec3::Y * d.g * l;
            let r = d.size * (2.6 + 0.9 * hash(i as u32)) * (0.55 + 0.45 * smooth(0.0, 0.10, a))
                + 0.012;
            let flat = (v.x * v.x + v.z * v.z).sqrt();
            let long = 1.0 + (flat / v.y.abs().max(1.0)).min(2.0) * 0.7;
            let (dx, dz) = if flat > 0.1 {
                (v.x / flat, v.z / flat)
            } else {
                (1.0, 0.0)
            };
            let k = (1.0 - smooth(life * 0.35, life, a)) * 1.25;
            let (cx, cy) = ((p.x + EDGE) * sx, (p.z - FAR) * sy);
            let e = r * long;
            let (x0, x1) = (
                ((cx - e * sx).max(0.0)) as usize,
                ((cx + e * sx) as usize + 1).min(MAP.0 - 1),
            );
            let (y0, y1) = (
                ((cy - e * sy).max(0.0)) as usize,
                ((cy + e * sy) as usize + 1).min(MAP.1 - 1),
            );
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (u, w) = ((x as f32 + 0.5 - cx) / sx, (y as f32 + 0.5 - cy) / sy);
                    let (a, b) = ((u * dx + w * dz) / (r * long), (w * dx - u * dz) / r);
                    let q = 1.0 - a * a - b * b;
                    if q > 0.0 {
                        self.map[y * MAP.0 + x][d.who] += q * k;
                    }
                }
            }
        }
        &self.map
    }
}
