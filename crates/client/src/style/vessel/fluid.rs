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
                    1.6
                } else {
                    0.22
                };
                if fill < 0.03 || h.blocked && f == h.victim {
                    continue;
                }
                let n = ((24.0 + 150.0 * h.power * h.power) * (0.25 + fill.min(1.0)) * share) as usize;
                let away = if f == h.victim { h.dir } else { -h.dir * 0.3 + Vec3::Y };
                let away = away.normalize_or(Vec3::X);
                let side = vec3(-away.y, away.x, 0.0);
                for i in 0..n {
                    // neighbours fly almost together: strands between them
                    let g = (i / 5) as f32;
                    let a = (hash(g as u32 * 7 + (h.t * 100.0) as u32) - 0.5) * 2.6 + (r() - 0.5) * 0.22;
                    let sp = (2.5 + 11.0 * h.power) * (0.35 + 0.75 * r());
                    let v = (away * a.cos() + side * a.sin()) * sp
                        + vec3(0.0, 1.8 * r(), (r() - 0.45) * 5.5);
                    s.push(Drop {
                        born: h.t + 0.012 * r(),
                        p: h.pos + v * 0.012,
                        v,
                        size: (0.017 + 0.070 * r().powi(4)) * (0.75 + 0.6 * h.power),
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
                        * skin[m.bone[i][k] as usize].transform_point3a(Vec3A::from_array(m.pos[i]));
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
        for i in 0..420 {
            let a = (i / 6) as f32 * 2.399 + r() * 0.12;
            let sp = 3.0 + 25.0 * r().powf(1.4);
            let v = vec3(a.cos(), a.sin(), (r() - 0.5) * 0.9) * sp;
            s.push(Drop {
                born: t + 0.01 * r(),
                p: p + v * 0.02,
                v,
                size: 0.07 + 0.22 * r().powi(3),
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
    pub fn air(&self, f: &Frame, o: &mut Tris) {
        let (right, up) = f.eye.axes();
        let t = f.action_t;
        let see = right.cross(up);
        // a spot stretched from a to b
        let mut spot = |a: Vec3, b: Vec3, r: f32, c: Color| {
            let d = b - a;
            let d = d - see * d.dot(see);
            let l = d.length();
            let x = if l > 1e-4 { d / l } else { right };
            let y = x.cross(see);
            let (m, x, y) = ((a + b) * 0.5, x * (r + l * 0.5), y * r);
            o.quad([m - x - y, m + x - y, m + x + y, m - x + y], c);
        };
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
            let (p, q) = (d.at(a), d.at((a - 0.016).max(0.0)));
            let size = d.size * 1.9 * out.sqrt();
            spot(q, p, size, channel(d.who, 0.9));
            for k in 1..4 {
                let o = d.at((a - 0.011 * k as f32).max(0.0));
                spot(o, o, size * (0.85 - 0.2 * k as f32), channel(d.who, 0.6));
            }
            if d.strand && a < 0.42 {
                let n = &self.drops[(i + 1).min(self.drops.len() - 1)];
                let e = n.at((t - n.born).max(0.0));
                let l = e.distance(p);
                let k = (1.0 - a / 0.42) * (1.0 - l / 1.7);
                if k > 0.0 {
                    spot(p, e, size * 0.85, channel(d.who, 0.75 * k));
                }
            }
        }
        // ---- motes: living drops with a tail; pulled long when somebody draws them in
        for m in &f.motes {
            let who = m.from.unwrap_or(2);
            let v = m.vel.clamp_length_max(26.0);
            let s = m.size * 1.75;
            let ph = m.id as f32 * 2.1;
            spot(m.pos - v * 0.012, m.pos, s, channel(who, 1.1));
            for k in 0..3 {
                let a = f.t * (3.1 + k as f32) + ph + k as f32 * 2.1;
                let o = (right * a.cos() + up * (a * 1.3).sin()) * s * 0.55;
                spot(m.pos + o, m.pos + o, s * 0.6, channel(who, 0.6));
            }
            let tail = 2 + (m.pull * 6.0) as usize;
            for k in 1..=tail {
                let u = k as f32 / tail as f32;
                let w = (up * (f.t * 21.0 + k as f32 * 1.4 + ph).sin()) * 0.04 * u;
                let q = m.pos - v * (0.035 + 0.02 * m.pull) * k as f32 * 0.6 + w;
                spot(q + v * 0.012, q, s * lerp(0.75, 0.25, u), channel(who, 0.75));
            }
        }
        // ---- blows: jets that shoot out and tear off, still moving a little while the world stands
        for h in &f.hits {
            let a = h.action_age + 0.10 * h.age.min(h.hit.stop) / h.hit.stop.max(0.01) * 0.5;
            let pw = h.hit.power;
            if a > 0.45 || h.hit.blocked {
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
                let n = 7 + (pw * 13.0) as u32;
                let base = if *who == h.hit.victim { h.hit.dir } else { -h.hit.dir };
                let base = base.y.atan2(base.x);
                for i in 0..n {
                    let k = |j: u32| hash((h.hit.t * 1000.0) as u32 * 31 + i * 17 + j + *who as u32 * 501);
                    let off = (k(1) - 0.5) * TAU * 0.92;
                    let long = 0.35 + 0.65 * (off * 0.5).cos().powi(2);
                    let l = (0.55 + 2.7 * pw * pw) * long * (0.45 + 0.75 * k(2)) * if big { 1.35 } else { 1.0 };
                    let dir = right * (base + off).cos() + up * (base + off).sin();
                    let bend = up * -(a * a * 9.0) + right.cross(up) * 0.0;
                    let head = l * (1.0 - (-a * 26.0).exp());
                    let tail = l * smooth(0.03, 0.30, a) * 1.02;
                    if head - tail < 0.02 {
                        continue;
                    }
                    let r = (0.055 + 0.15 * pw * k(3)) * wet * (1.0 - smooth(0.12, 0.4, a) * 0.6);
                    for j in 0..6 {
                        let u0 = lerp(tail, head, j as f32 / 6.0);
                        let u1 = lerp(tail, head, (j + 1) as f32 / 6.0);
                        let p = |u: f32| h.hit.pos + dir * u + bend * (u / l) + up * ((u * 7.0 + k(4) * 6.0).sin() * 0.02 * u);
                        spot(
                            p(u0),
                            p(u1),
                            r * lerp(1.15, 0.42, u0 / l),
                            channel(*who, 0.8),
                        );
                    }
                    spot(
                        h.hit.pos + dir * head + bend,
                        h.hit.pos + dir * head + bend,
                        r * 0.95,
                        channel(*who, 0.9),
                    );
                }
            }
            if big {
                self.wave(&mut spot, f, h.hit.pos, a);
            }
        }
        // ---- strokes: what is thrown off the weapon
        for r in &f.ribbons {
            let fill = f.fighters[r.fighter].fill;
            for w in r.points.windows(2) {
                let k = (1.0 - w[1].2 / 0.12).max(0.0);
                if k <= 0.0 {
                    continue;
                }
                // a sheet near the weapon, torn into threads and drops behind it
                for j in 0..11u32 {
                    let z = 0.12 + 0.88 * j as f32 / 10.0;
                    let id = |i: u32| hash(i * 7 + j * 131 + r.fighter as u32 * 17);
                    let at = (t - w[1].2) * 95.0;
                    let n = lerp(id(at as u32), id(at as u32 + 1), at.fract());
                    let (p, q) = (w[0].0.lerp(w[0].1, z), w[1].0.lerp(w[1].1, z));
                    let gone = (1.0 - k) * 1.25;
                    let a = (0.25 + 0.75 * fill.min(1.0)) * smooth(gone - 0.25, gone + 0.25, 0.25 + 0.75 * n) * (0.35 + 0.65 * z);
                    let s = 0.085 * (0.5 + 0.5 * k) * (0.6 + 0.5 * n);
                    if a > 0.05 {
                        spot(p, q, s, channel(r.fighter, 0.34 * a));
                    }
                }
            }
        }
        // ---- charging: the wet of the deck rises and winds into him
        let b = &f.fighters;
        if b.len() == 2 && b[1].charge > 0.0 {
            let b = &b[1];
            let mid = b.root + vec3(-0.1 * b.facing, 1.1, 0.0);
            for i in 0..64u32 {
                let k = |j: u32| hash(i * 13 + j + 900);
                let clock = t * (1.1 + 1.2 * b.charge) + k(0);
                let u = clock.fract();
                let r = 3.4 * (1.0 - u).powf(1.3) * (0.5 + 0.6 * k(1)) + 0.3;
                let a = k(2) * TAU + u * 3.2 * if i % 2 == 0 { 1.0 } else { 0.6 };
                let p = |r: f32, a: f32| {
                    let q = mid + right * (a.cos() * r) + up * (a.sin() * r * 0.75);
                    vec3(q.x, q.y.max(0.04), q.z)
                };
                let s = (0.03 + 0.05 * k(3)) * smooth(0.0, 0.15, u) * smooth(1.0, 0.85, u) * smooth(0.0, 0.25, b.charge);
                spot(p(r, a), p(r + 0.10 + 0.25 * u, a - 0.13), s, channel(1, 0.95));
            }
        }
        if let Some((p, a)) = f.blast {
            // the burst itself: thick rays, then the ring of drops takes over
            for i in 0..34u32 {
                let k = |j: u32| hash(i * 11 + j + 7000);
                let th = k(0) * TAU;
                let l = 2.0 + 6.5 * k(1);
                let head = l * (1.0 - (-a * 9.0).exp());
                let tail = l * smooth(0.02, 0.55, a);
                let dir = right * th.cos() + up * th.sin();
                let r = (0.14 + 0.34 * k(2)) * (1.0 - smooth(0.2, 0.7, a) * 0.7);
                if head > tail {
                    for j in 0..6 {
                        let u = |j: usize| lerp(tail, head, j as f32 / 6.0);
                        spot(p + dir * u(j), p + dir * u(j + 1), r * lerp(1.0, 0.3, u(j) / l), channel(0, 0.7));
                    }
                }
            }
        }
    }

    /// The smash: a breaker of light that runs out from the fist.
    fn wave(&self, spot: &mut impl FnMut(Vec3, Vec3, f32, Color), f: &Frame, p: Vec3, a: f32) {
        let (right, up) = f.eye.axes();
        let far = 0.4 + 6.8 * (1.0 - (-a * 7.5).exp());
        let thin = 1.0 - smooth(0.06, 0.42, a);
        for layer in 0..4u32 {
            let back = layer as f32 * 0.17 * (1.0 + a * 5.0);
            let mut last: Option<Vec3> = None;
            for i in 0..=56u32 {
                let u = i as f32 / 56.0;
                let th = lerp(-0.62, 1.45, u);
                let n = (u * 21.0 + layer as f32 * 2.0).sin() * 0.5 + (u * 47.0 + a * 9.0 + layer as f32).sin() * 0.3;
                let r = (far - back) * (1.0 + 0.10 * n * (0.3 + a * 3.0)) * lerp(1.0, 0.72, u * u);
                let mut q = p + (right * th.cos() + up * th.sin()) * r.max(0.0);
                q.y = q.y.max(0.10 + 0.06 * n);
                if let Some(o) = last {
                    let lip = (std::f32::consts::PI * u).sin().powf(0.5);
                    let s = (0.30 - 0.05 * layer as f32) * thin * (0.45 + 0.7 * lip) * (0.75 + 0.4 * n);
                    if s > 0.02 {
                        spot(o, q, s, channel(1, 0.36));
                    }
                }
                last = Some(q);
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
            let life = 3.6 + 3.0 * hash(i as u32 * 3);
            if a < 0.0 || a > life {
                continue;
            }
            let p = d.at(l);
            if p.y > 0.5 {
                continue;
            }
            let v = d.v - Vec3::Y * d.g * l;
            let r = d.size * (2.6 + 0.9 * hash(i as u32)) * (0.55 + 0.45 * smooth(0.0, 0.10, a)) + 0.012;
            let flat = (v.x * v.x + v.z * v.z).sqrt();
            let long = 1.0 + (flat / v.y.abs().max(1.0)).min(2.0) * 0.7;
            let (dx, dz) = if flat > 0.1 { (v.x / flat, v.z / flat) } else { (1.0, 0.0) };
            let k = (1.0 - smooth(life * 0.35, life, a)) * 1.25;
            let (cx, cy) = ((p.x + EDGE) * sx, (p.z - FAR) * sy);
            let e = r * long;
            let (x0, x1) = (((cx - e * sx).max(0.0)) as usize, ((cx + e * sx) as usize + 1).min(MAP.0 - 1));
            let (y0, y1) = (((cy - e * sy).max(0.0)) as usize, ((cy + e * sy) as usize + 1).min(MAP.1 - 1));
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
