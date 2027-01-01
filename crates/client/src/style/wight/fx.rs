//! Light as wet threads, shards and cracks; black scraps; moths. Every shape is a function of time and a number,
//! so any moment can be drawn on its own.
use godot::builtin::Color;
use gutterglow_stage::ease::{hash, lerp, smooth};
use gutterglow_stage::fight::{EDGE, Kind};
use gutterglow_stage::show::{Cast, Frame, HitNow, MoteNow, Ribbon};
use gutterglow_stage::{Quat, Vec3, vec3};

use super::data::Extra;
use super::figure::{Rgb, Skin, hue, jerk, rgb};
use super::forms::{Growth, of};
use super::stage::{curve, sag};
use crate::kit::{Layer, Tris};

const TAU: f32 = std::f32::consts::TAU;

/// What the shaders make of a shape: added to uv.y as whole numbers.
pub mod kind {
    pub const THREAD: f32 = 0.0;
    pub const SHARD: f32 = 1.0;
    pub const SOFT: f32 = 2.0;
    pub const STAR: f32 = 3.0;
    pub const WING: f32 = 4.0;
    pub const SCRAP: f32 = 5.0;
}

/// Eye, picture axes and the width of a pixel at distance 1.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub px: f32,
}

/// A line that faces the camera, never thinner than about a pixel (it gets fainter instead).
pub fn strand(
    l: &mut Tris,
    v: &View,
    p: &[Vec3],
    w: &dyn Fn(f32) -> f32,
    c: &dyn Fn(f32) -> Color,
    k: f32,
) {
    let n = p.len();
    if n < 2 {
        return;
    }
    let first = l.v.len() as i32;
    for i in 0..n {
        let u = i as f32 / (n - 1) as f32;
        let d = p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)];
        let to = v.eye - p[i];
        let s = d.cross(to).normalize_or_zero();
        let least = v.px * to.length() * 1.5;
        let r = w(u);
        let thin = (r / least).min(1.0);
        let r = r.max(least);
        let mut q = c(u);
        q.a *= thin;
        l.vertex(p[i] - s * r, to, q, (u, k + 0.012));
        l.vertex(p[i] + s * r, to, q, (u, k + 0.988));
    }
    for i in 0..n as i32 - 1 {
        let q = first + i * 2;
        l.i.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]);
    }
}
pub fn sprite(l: &mut Tris, at: Vec3, x: Vec3, y: Vec3, c: Color, k: f32) {
    let uv = [(0.0, 0.012), (1.0, 0.012), (1.0, 0.988), (0.0, 0.988)];
    let p = [at - x - y, at + x - y, at + x + y, at - x + y];
    let q: Vec<i32> = (0..4)
        .map(|i| l.vertex(p[i], Vec3::Z, c, (uv[i].0, uv[i].1 + k)))
        .collect();
    l.i.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
}
/// A curved sliver: a piece of a ring that tapers to both ends.
#[allow(clippy::too_many_arguments)]
fn sliver(l: &mut Tris, at: Vec3, x: Vec3, y: Vec3, r: f32, bend: f32, w: f32, c: Color, k: f32) {
    let n = 9;
    let first = l.v.len() as i32;
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let a = (u - 0.5) * bend;
        let o = |q: f32| {
            at + (x * a.sin() + y * (a.cos() - 1.0)) * (r / bend.max(0.1) * 2.0)
                + (x * a.sin() + y * a.cos()) * q
        };
        let t = w * (u * std::f32::consts::PI).sin().max(0.0).powf(0.8) * (1.15 - 0.5 * u);
        l.vertex(o(-t), Vec3::Z, c, (u, k + 0.012));
        l.vertex(o(t * 0.6), Vec3::Z, c, (u, k + 0.988));
    }
    for i in 0..n {
        let q = first + i * 2;
        l.i.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]);
    }
}

/// Lightning that stays: a jagged line with children. It grows out, then goes dark from the root.
#[allow(clippy::too_many_arguments)]
fn crack(
    l: &mut Tris,
    v: &View,
    at: Vec3,
    dir: Vec3,
    long: f32,
    w: f32,
    seed: u32,
    deep: u32,
    grow: f32,
    fade: f32,
    c: Rgb,
    a: f32,
) {
    let n = 9;
    let side = dir
        .cross((v.eye - at).normalize_or(Vec3::Z))
        .normalize_or(Vec3::Y);
    let mut p = vec![at];
    let mut d = dir;
    for i in 0..n {
        let k = (hash(seed * 17 + i) - 0.5) * 2.4;
        d = (d * 0.8 + side * k * 0.8 + dir * 0.35).normalize_or(dir);
        let q = p[i as usize] + d * (long / n as f32) * (0.7 + 0.6 * hash(seed * 13 + i));
        p.push(q);
    }
    let shown = ((n as f32) * grow.clamp(0.0, 1.0)).ceil() as usize;
    if shown < 1 {
        return;
    }
    let cut = &p[..=shown];
    strand(
        l,
        v,
        cut,
        &|u| w * (1.08 - u * grow.min(1.0)),
        &|u| {
            rgb(
                c,
                a * smooth(
                    fade - 0.35,
                    fade + 0.05,
                    u + 0.0001 + if fade <= 0.0 { 1.0 } else { 0.0 },
                ),
            )
        },
        kind::THREAD,
    );
    if deep == 0 {
        return;
    }
    for (i, at) in p.iter().enumerate().take(shown.min(n as usize)).skip(1) {
        let s = seed * 31 + i as u32 * 7 + deep;
        if hash(s) < 0.62 {
            let g = if hash(s + 1) < 0.5 { 1.0 } else { -1.0 };
            let q = Quat::from_axis_angle(
                (v.eye - at).normalize_or(Vec3::Z),
                g * (0.45 + 0.6 * hash(s + 2)),
            );
            let u = i as f32 / n as f32;
            crack(
                l,
                v,
                *at,
                q * dir,
                long * (0.35 + 0.35 * hash(s + 3)) * (1.1 - u * 0.5),
                w * 0.55,
                s,
                deep - 1,
                (grow - u) / (1.0 - u * 0.7),
                fade - u * 0.6,
                c,
                a,
            );
        }
    }
}

/// Where something thrown is after `t`, with drag.
fn thrown(p: Vec3, v: Vec3, g: f32, t: f32) -> Vec3 {
    let k = 2.2;
    let e = (1.0 - (-k * t).exp()) / k;
    p + v * e - Vec3::Y * (g * (t - e) / k)
}

pub struct Fx {
    /// added light
    pub hot: Layer,
    /// black, and other things that cover
    pub ink: Layer,
    /// solid things that grow out of a wight
    pub flesh: Layer,
    pub calm: bool,
}

impl Fx {
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        cast: &Cast,
        x: &[Extra],
        skins: &[Skin],
        f: &Frame,
        v: &View,
        fight: bool,
    ) {
        for s in skins {
            let Some(b) = &s.body else { continue };
            if b.gone {
                continue;
            }
            self.heart(cast, s, v, f.t);
            self.grow(cast, s, v);
            let strings = of(b.who).strings();
            if strings || s.wight < 0.5 {
                self.halo(cast, s, v, f.t);
            }
            let flung = f.hits.iter().any(|h| {
                f.fighters[h.hit.victim.min(f.fighters.len() - 1)].who == b.who
                    && matches!(h.hit.kind, Kind::Hit | Kind::Launcher | Kind::Smash)
            });
            if flung {
                self.wake(&x[b.who], s, v, f.t);
            }
            if strings || s.wight < 0.5 {
                self.fingers(cast, &x[b.who], s, v, f.t);
            }
            self.loose(cast, &x[b.who], s, v, f.t);
        }
        for r in &f.ribbons {
            self.trail(cast, skins, r, v);
        }
        for m in &f.motes {
            self.mote(m, skins, cast, v, f.t);
        }
        for h in &f.hits {
            self.hit(h, skins, v, f);
        }
        if let Some((p, a)) = f.blast {
            self.apart(cast, &x[0], &skins[0], p, a, v);
        }
        for (e, a) in &f.events {
            if e.kind == "undone" {
                // somebody is used up: nothing but black scraps and a few threads comes down
                let n = 30;
                self.scraps(e.at, Vec3::Y * 2.0, *a, n, (e.t * 311.0) as u32, 1.5, v);
                self.scraps(
                    e.at - Vec3::Y * 0.5,
                    Vec3::Y * 1.0,
                    *a * 0.8,
                    n,
                    (e.t * 353.0) as u32,
                    1.5,
                    v,
                );
            }
            if ["land", "skid", "dash", "slam", "launch", "step"].contains(&e.kind) {
                self.dust(
                    e.at,
                    *a,
                    e.power * if e.kind == "step" { 0.45 } else { 1.0 },
                    (e.t * 977.0) as u32,
                    v,
                );
            }
        }
        if fight {
            self.moths(skins, cast, v, f.t);
        }
        self.flesh.flush();
        self.ink.flush();
        self.hot.flush();
    }

    /// What the form adds to the body.
    pub fn grow(&mut self, cast: &Cast, s: &Skin, v: &View) {
        let (Some(b), Some(st)) = (&s.body, &s.state) else {
            return;
        };
        if st.wight < 0.02 {
            return;
        }
        let mut g = Growth {
            flesh: &mut self.flesh.tris,
            hot: &mut self.hot.tris,
            v: *v,
            w: b.world,
            hue: hue(b.who, 0.0, 1.0),
            ghost: st.ghost,
        };
        of(b.who).grow(&cast.models[b.who], s, st, &mut g);
    }

    fn heart(&mut self, cast: &Cast, s: &Skin, v: &View, t: f32) {
        let Some(b) = &s.body else { return };
        if b.fill < 0.01 {
            return;
        }
        let m = &cast.models[b.who];
        let k = m.height / 2.0;
        let at = s.heart(m);
        let to = (v.eye - at).normalize();
        let at = at + to * 0.42 * k;
        let beat = 0.5 + 0.5 * (t * 6.0).sin();
        let r = k
            * (0.20
                + 0.16 * smooth(0.0, 1.0, b.fill)
                + 0.20 * b.gulp
                + 0.10 * s.wight
                + 0.04 * beat
                + 0.12 * b.charge);
        let g = Quat::from_axis_angle(to, 0.35 + 0.12 * jerk(t, 12.0, 4) * s.wight);
        let c = hue(b.who, 0.0, s.wight);
        let a = (0.45 + 0.30 * b.gulp + 0.25 * s.wight)
            * smooth(0.0, 0.12, b.fill)
            * (1.0 - 0.7 * b.hurt);
        sprite(
            &mut self.hot.tris,
            at,
            g * v.right * r,
            g * v.up * r * 1.25,
            rgb(c, a),
            kind::STAR,
        );
        // the haze round him takes the colour
        let mid = s.heart(m) - to * 0.8;
        let r = k * (1.5 + 0.5 * s.over + 0.8 * s.wight);
        sprite(
            &mut self.hot.tris,
            mid,
            v.right * r,
            v.up * r,
            rgb(
                hue(b.who, 0.3, s.wight),
                0.030 * smooth(0.1, 1.0, b.fill) + 0.012 * s.wight,
            ),
            kind::SOFT,
        );
    }

    /// Curved shards circle the head; now and then one lets go, runs down and is replaced.
    fn halo(&mut self, cast: &Cast, s: &Skin, v: &View, t: f32) {
        let Some(b) = &s.body else { return };
        let on = s.over.max(s.wight);
        if on < 0.03 {
            return;
        }
        let m = &cast.models[b.who];
        let k = m.height / 2.0;
        let mid = s.at(m.bone("head")) + Vec3::Y * 0.12 * k;
        let n = 13 + (15.0 * s.wight) as u32;
        let tilt = Quat::from_rotation_z(0.30 * b.facing + 0.05 * (t * 1.1).sin())
            * Quat::from_rotation_x(1.02);
        for i in 0..n {
            let ring = i % 3;
            let r = k * (0.50 + 0.13 * ring as f32 + 0.22 * s.wight) * (0.9 + 0.2 * hash(i + 3));
            let speed = [0.9, -0.55, 0.35][ring as usize] * (1.0 + 1.2 * s.wight);
            let life = 1.5 + hash(i + 7);
            let p = t / life + hash(i + 11);
            let (round, x) = (p.floor(), p.fract());
            let seed = i * 97 + round as u32;
            let g = i as f32 / n as f32 * TAU + t * speed + hash(seed) * 1.5;
            let drop = smooth(0.66, 1.0, x);
            let (sn, cs) = g.sin_cos();
            let y = tilt * vec3(sn, cs, 0.0);
            let xx = tilt * vec3(cs, -sn, 0.0) * speed.signum();
            let fall = Vec3::Y * (-1.5 * k * drop * drop);
            let a = on * smooth(0.0, 0.12, x) * (1.0 - smooth(0.9, 1.0, x));
            let c = hue(
                b.who,
                if hash(seed + 5) < 0.45 { 1.0 } else { 0.0 },
                s.wight,
            );
            let size = k * (0.13 + 0.13 * hash(seed + 1)) * (1.0 + 0.5 * s.wight);
            let at = mid + y * r + fall;
            let (px, py) = if drop > 0.05 {
                (xx.lerp(-Vec3::Y, drop.min(1.0)).normalize(), y)
            } else {
                (xx, y)
            };
            sliver(
                &mut self.ink.tris,
                at,
                px,
                py,
                size * 1.12,
                1.1,
                size * 0.16,
                Color::from_rgba(0.0, 0.0, 0.0, 0.8 * a),
                kind::SCRAP,
            );
            sliver(
                &mut self.hot.tris,
                at,
                px,
                py,
                size,
                1.1,
                size * 0.105,
                rgb(c, 0.75 * a),
                kind::SHARD,
            );
            if x > 0.45 {
                // it drips
                let e = at + px * size * 0.9;
                let long = k * 0.5 * smooth(0.45, 0.8, x) * (1.0 - drop);
                strand(
                    &mut self.hot.tris,
                    v,
                    &[e, e - Vec3::Y * long * 0.6, e - Vec3::Y * long],
                    &|u| 0.006 * k * (0.5 + 1.6 * u * u),
                    &|_| rgb(c, 0.5 * a),
                    kind::THREAD,
                );
            }
        }
        if s.wight > 0.05 {
            // rays that will not hold still, behind the head
            let to = (v.eye - mid).normalize();
            for i in 0..22u32 {
                let q = i * 5 + (t * 14.0) as u32 * 53;
                let g = i as f32 / 22.0 * TAU + 0.12 * jerk(t, 14.0, i);
                let d = v.right * g.cos() + v.up * g.sin();
                let long = k * (0.30 + 0.75 * hash(q) * hash(q + 1)) * s.wight;
                let a = mid - to * 0.35 * k;
                strand(
                    &mut self.hot.tris,
                    v,
                    &[
                        a + d * 0.24 * k,
                        a + d * (0.24 * k + long * 0.5),
                        a + d * (0.24 * k + long),
                    ],
                    &|u| 0.013 * k * (1.02 - u),
                    &|u| rgb(hue(b.who, 0.0, 1.0), 0.5 * s.wight * (1.1 - u)),
                    kind::THREAD,
                );
            }
        }
    }

    /// Threads between the fingers of both hands, to shoulders and ground, with drops running down them.
    fn fingers(&mut self, cast: &Cast, x: &Extra, s: &Skin, v: &View, t: f32) {
        let Some(b) = &s.body else { return };
        let on = (0.55 * s.over).max(s.wight);
        if on < 0.05 {
            return;
        }
        let m = &cast.models[b.who];
        let k = m.height / 2.0;
        let tip: Vec<Vec3> = x.tips.iter().map(|(b, p)| s.on(m, *b, *p)).collect();
        let ground = if b.root.x.abs() < EDGE + 0.2 && b.root.y > -0.2 {
            0.02
        } else {
            b.root.y - 1.0
        };
        let c = hue(b.who, 0.15, s.wight);
        let lag = -b.vel * 0.05;
        let mut line = |p: &[Vec3], w: f32, a: f32, seed: u32| {
            strand(
                &mut self.ink.tris,
                v,
                p,
                &|_| w * 1.9,
                &|_| Color::from_rgba(0.0, 0.0, 0.0, 0.55 * a),
                kind::THREAD,
            );
            strand(
                &mut self.hot.tris,
                v,
                p,
                &|_| w,
                &|_| rgb(c, 0.40 * a),
                kind::THREAD,
            );
            // drops
            for q in 0..2u32 {
                let u = (t * (0.25 + 0.2 * hash(seed + q)) + hash(seed + 9 + q)).fract();
                let at = p[((p.len() - 1) as f32 * u) as usize];
                strand(
                    &mut self.hot.tris,
                    v,
                    &[0.075f32, 0.045, 0.02, 0.005, -0.006, -0.016, -0.022]
                        .map(|y| at + Vec3::Y * y * k),
                    &|u| w * (0.3 + 2.5 * (u * u * std::f32::consts::PI).sin().max(0.0)),
                    &|_| rgb(c, 0.8 * a),
                    kind::THREAD,
                );
            }
        };
        let wave = |p: Vec<Vec3>, seed: u32, amp: f32| -> Vec<Vec3> {
            let n = p.len() as f32 - 1.0;
            p.iter()
                .enumerate()
                .map(|(i, q)| {
                    let u = i as f32 / n;
                    let h = (u * std::f32::consts::PI).sin();
                    let o = hash(seed) * 6.0;
                    *q + vec3(
                        (t * 2.1 + u * 7.0 + o).sin(),
                        0.4 * (t * 1.7 + u * 9.0 + o).cos(),
                        (t * 1.4 + u * 5.0 + o).sin(),
                    ) * (amp * h)
                        + lag * h
                })
                .collect()
        };
        for i in 0..10u32 {
            let a = tip[i as usize];
            // down to the ground and along it
            if hash(i + 60) < 0.45 + 0.6 * s.wight {
                let h = (a.y - ground).max(0.0);
                let end = vec3(
                    a.x + (hash(i + 61) - 0.5) * 0.8 * k,
                    ground,
                    a.z + 0.3 * hash(i + 62),
                );
                let mut p = vec![a];
                let w = 0.10 * k * (1.0 + s.wight);
                p.push(
                    a.lerp(end, 0.4) + vec3(w * (t * 1.3 + i as f32).sin(), -h * 0.10, 0.0) + lag,
                );
                p.push(a.lerp(end, 0.8) + vec3(w * (t * 1.1 + i as f32 * 2.0).cos(), 0.0, 0.0));
                p.push(end);
                if s.wight > 0.3 {
                    p.push(end + vec3((hash(i + 63) - 0.5) * 2.0 * k, 0.0, 0.3));
                }
                line(
                    &curve(&p, 22),
                    0.0045 * k * (1.0 + 0.7 * s.wight),
                    on,
                    i * 3,
                );
            }
        }
        if s.wight > 0.02 || s.over > 0.5 {
            // loops from hand to hand and to the shoulders, as if he were his own puppet
            let sh = [s.at(m.bone("ruparm")), s.at(m.bone("luparm"))];
            let hip = s.at(m.bone("pelvis"));
            let count = if s.wight > 0.02 { 15 } else { 4 };
            for i in 0..count {
                let q = i as u32;
                let a = tip[(q * 3 % 10) as usize];
                let e = match i % 3 {
                    0 => tip[((q * 7 + 5) % 10) as usize],
                    1 => sh[(i / 3) % 2],
                    _ => hip + vec3((hash(q + 4) - 0.5) * 0.4, 0.0, 0.2),
                };
                let far = a.distance(e);
                let p = wave(
                    sag(a, e, 0.10 * k + far * (0.10 + 0.28 * hash(q + 90)), 26),
                    q,
                    0.05 * k + 0.05 * k * s.wight,
                );
                line(
                    &p,
                    0.0042 * k * (1.0 + 0.6 * s.wight),
                    if s.wight > 0.02 { s.wight } else { 0.6 * on },
                    q * 7 + 100,
                );
            }
        }
    }

    /// In overdraft veins lift off the skin and wave; on the wight they stand away from it.
    fn loose(&mut self, cast: &Cast, x: &Extra, s: &Skin, v: &View, t: f32) {
        let Some(b) = &s.body else { return };
        let on = (0.5 * s.over).max(s.wight * of(b.who).loose());
        if on < 0.05 {
            return;
        }
        let k = cast.models[b.who].height / 2.0;
        let mid = s.heart(&cast.models[b.who]);
        for (i, q) in x
            .threads
            .iter()
            .enumerate()
            .skip(6)
            .step_by(3)
            .take(14 + (34.0 * s.wight) as usize)
        {
            let seed = i as u32;
            let p: Vec<Vec3> = q.iter().map(|i| s.vertex(*i)).collect();
            let n = p.len();
            let root = p[0];
            let out = (p[n - 1] - mid).normalize_or(Vec3::Y);
            let long = k * (0.25 + 0.55 * hash(seed)) * on;
            let end = p[n - 1];
            let c = hue(b.who, if hash(seed + 2) < 0.5 { 1.0 } else { 0.0 }, s.wight);
            let mut g = vec![root.lerp(end, 0.5), end];
            for j in 1..=6 {
                let u = j as f32 / 6.0;
                let w = 0.13
                    * k
                    * u
                    * vec3(
                        (t * 3.1 + u * 5.0 + seed as f32).sin(),
                        (t * 2.3 + u * 6.0 + seed as f32 * 1.7).cos(),
                        0.6 * (t * 2.0 + seed as f32).sin(),
                    );
                g.push(end + out * long * u + w - b.vel * 0.05 * u + Vec3::Y * long * 0.35 * u * u);
            }
            strand(
                &mut self.hot.tris,
                v,
                &curve(&g[1..], 16),
                &|u| 0.0075 * k * (1.05 - u),
                &|u| rgb(c, 0.55 * on * (1.0 - u * 0.7)),
                kind::THREAD,
            );
        }
    }

    /// Somebody who is flung leaves threads in the air.
    fn wake(&mut self, x: &Extra, s: &Skin, v: &View, t: f32) {
        let Some(b) = &s.body else { return };
        let on = smooth(11.0, 22.0, b.vel.length()) * if b.airborne { 1.0 } else { 0.0 };
        if on < 0.05 {
            return;
        }
        for i in 0..14u32 {
            let q = &x.threads[(i * 5) as usize % x.threads.len()];
            let a = s.vertex(q[q.len() - 1]);
            let long = 0.07 + 0.10 * hash(i + 40);
            let p: Vec<Vec3> = (0..=10)
                .map(|j| {
                    let u = j as f32 / 10.0;
                    a - b.vel * long * u
                        + vec3(
                            (t * 9.0 + u * 7.0 + i as f32).sin(),
                            (t * 8.0 + u * 6.0 + i as f32 * 2.0).cos(),
                            0.0,
                        ) * 0.30
                            * u
                        - Vec3::Y * (0.8 * u * u)
                })
                .collect();
            let c = hue(b.who, if i % 3 == 0 { 1.0 } else { 0.0 }, s.wight);
            strand(
                &mut self.hot.tris,
                v,
                &p,
                &|u| 0.022 * (1.05 - u),
                &|u| rgb(c, 0.7 * on * (1.0 - u)),
                kind::THREAD,
            );
        }
    }

    /// The way of a weapon: a skein of strings drawn through the air, some of them already torn.
    fn trail(&mut self, cast: &Cast, skins: &[Skin], r: &Ribbon, v: &View) {
        let Some(s) = skins
            .iter()
            .find(|s| s.body.as_ref().is_some_and(|b| b.who == r.fighter))
        else {
            return;
        };
        let Some(b) = &s.body else { return };
        let k = cast.models[b.who].size;
        let step = (r.points.len() / 40).max(1);
        let mut pts: Vec<_> = r.points.iter().rev().step_by(step).copied().collect();
        if pts.len() < 3 {
            return;
        }
        if r.fighter == 1 && s.wight.max(s.over) > 0.05 {
            // his arm is longer than the one the way was worked out for
            let hand = s.at(cast.models[1].bone("rf1a"));
            let d = hand - (pts[0].0 + pts[0].1) * 0.5;
            pts.iter_mut().for_each(|p| {
                p.0 += d;
                p.1 += d;
            });
        }
        let lanes = if r.thrust { 9 } else { 15 };
        for i in 0..lanes {
            let q = i as f32 / (lanes - 1) as f32;
            let seed = i as u32 * 13 + r.fighter as u32 * 7;
            let life = 0.045 + 0.11 * hash(seed) * if i == lanes - 1 { 1.4 } else { 1.0 };
            let q = (q + 0.09 * (hash(seed + 5) - 0.5)).clamp(0.0, 1.0);
            let across = if r.thrust {
                q
            } else {
                1.0 - (1.0 - q).powf(1.6)
            };
            let p: Vec<Vec3> = pts
                .iter()
                .filter(|p| p.2 < life)
                .map(|p| {
                    let u = p.2 / life;
                    let w = across
                        + 0.05 * (u * 5.0 + seed as f32 * 1.7).sin()
                        + 0.12 * u * (u * 11.0 + seed as f32).sin();
                    p.0.lerp(p.1, w)
                })
                .collect();
            if p.len() < 5 {
                continue;
            }
            let p = curve(&p.iter().step_by(3).copied().collect::<Vec<_>>(), 40);
            let heavy = if i == lanes - 1 {
                1.5
            } else {
                0.25 + 0.95 * hash(seed + 3).powi(2)
            };
            let c = hue(b.who, if i % 3 == 1 { 1.0 } else { 0.0 }, s.wight);
            let lit = 0.30 + 0.70 * smooth(0.0, 0.5, b.fill);
            strand(
                &mut self.ink.tris,
                v,
                &p,
                &|u| k * 0.055 * heavy * (1.05 - u),
                &|u| Color::from_rgba(0.004, 0.004, 0.005, 0.85 * (1.0 - u)),
                kind::THREAD,
            );
            strand(
                &mut self.hot.tris,
                v,
                &p,
                &|u| {
                    k * 0.024 * heavy * (1.05 - u) * (0.55 + 0.45 * (u * 17.0 + seed as f32).sin())
                },
                &|u| rgb(c, 0.55 * lit * (1.0 - u * u)),
                kind::THREAD,
            );
        }
    }

    /// Light lies about as pale moths. Whoever is near enough draws them in, and they come apart into a thread.
    fn mote(&mut self, m: &MoteNow, skins: &[Skin], cast: &Cast, v: &View, t: f32) {
        let o = hash(m.id) * TAU;
        let near = skins
            .iter()
            .filter_map(|s| s.body.as_ref().filter(|b| !b.gone).map(|b| (s, b)))
            .min_by(|a, b| {
                a.0.at(0)
                    .distance(m.pos)
                    .total_cmp(&b.0.at(0).distance(m.pos))
            });
        let mut c = match m.from {
            Some(w) => hue(w, 0.0, 0.0),
            None => [1.0, 0.80, 0.38],
        };
        let r = m.size * 1.55;
        if r <= 0.001 {
            return;
        }
        if let Some((s, b)) = near {
            let h = s.heart(&cast.models[b.who]);
            if m.pull > 0.0 {
                let a = hue(b.who, 0.0, 0.0);
                c = std::array::from_fn(|i| lerp(c[i], a[i], m.pull));
                let side =
                    (h - m.pos).cross(v.eye - h).normalize_or(Vec3::Y) * (hash(m.id + 3) - 0.5);
                let mid = m.pos.lerp(h, 0.5) + side * 0.8 * (1.0 - m.pull) + vec3(0.0, 0.10, 0.1);
                let p = curve(&[m.pos, mid, h + (v.eye - h).normalize() * 0.35], 14);
                strand(
                    &mut self.hot.tris,
                    v,
                    &p,
                    &|u| 0.03 * (1.1 - u),
                    &|u| rgb(c, 0.75 * m.pull * (1.0 - 0.6 * u)),
                    kind::THREAD,
                );
            }
        }
        // wings
        let flap = (t * 17.0 + o * 3.0).sin() * 0.75 + 0.35;
        let tilt = Quat::from_axis_angle((v.eye - m.pos).normalize(), 0.5 * (t * 2.1 + o).sin());
        let (rt, up) = (tilt * v.right, tilt * v.up);
        let fw = v.eye - m.pos;
        let fw = fw.normalize();
        for g in [-1.0f32, 1.0] {
            let out = (rt * g * flap.cos() + fw * flap.sin() + up * 0.25).normalize();
            sprite(
                &mut self.ink.tris,
                m.pos + out * r * 0.72,
                out * r * 0.85 * g,
                up * r * 0.85,
                Color::from_rgba(0.01, 0.01, 0.01, 0.5 * (1.0 - m.pull)),
                kind::WING,
            );
            sprite(
                &mut self.hot.tris,
                m.pos + out * r * 0.72,
                out * r * 0.72 * g,
                up * r * 0.72,
                rgb(c, 0.85 * (1.0 - 0.5 * m.pull)),
                kind::WING,
            );
        }
        strand(
            &mut self.hot.tris,
            v,
            &[m.pos + up * r * 0.5, m.pos, m.pos - up * r * 0.75],
            &|u| r * 0.20 * (u * 3.1).sin().max(0.1),
            &|_| rgb(c, 1.0),
            kind::THREAD,
        );
        sprite(
            &mut self.hot.tris,
            m.pos,
            v.right * r * 2.3,
            v.up * r * 2.3,
            rgb(c, 0.13),
            kind::SOFT,
        );
    }

    fn hit(&mut self, h: &HitNow, skins: &[Skin], v: &View, f: &Frame) {
        let p = h.hit.power;
        let big = matches!(h.hit.kind, Kind::Smash);
        let seed = (h.hit.t * 733.0) as u32;
        let to = (v.eye - h.hit.pos).normalize();
        let at = h.hit.pos + to * 0.6;
        let who = |i: usize| {
            skins
                .get(i)
                .and_then(|s| s.body.as_ref())
                .map_or(0, |b| b.who)
        };
        let (vi, at_) = (who(h.hit.victim), who(h.hit.attacker));
        let clash = h.hit.kind == Kind::Clash;
        let grab = h.hit.kind == Kind::Grab;
        // what the one who is hit had in him
        let had = f.fighters.get(h.hit.victim).map_or(0.0, |b| b.fill);
        let c = if h.hit.blocked || clash {
            hue(at_, 0.0, 0.0)
        } else {
            hue(vi, 0.0, 0.0)
        };
        let c2 = if clash {
            hue(vi, 0.0, 0.0)
        } else if big {
            hue(at_, 0.0, 1.0)
        } else {
            hue(vi, 1.0, 0.0)
        };
        let a = h.age;
        let size = (0.5 + 1.15 * p)
            * if big {
                1.7
            } else if h.hit.blocked || grab {
                0.6
            } else {
                1.0
            };
        let dir = h.hit.dir.normalize_or(Vec3::X);
        let stop = h.hit.stop;
        // 1. a black tear in the picture, thorns all round, longest the way the blow goes
        let k = 1.0 - smooth(stop * 0.55, stop + 0.09, a);
        if k > 0.0 {
            let n = 15;
            let frame = (a * 30.0) as u32;
            for i in 0..n {
                let q = seed + i * 11 + frame.min(3) * 101;
                let g = (i as f32 + 0.7 * hash(q)) / n as f32 * TAU;
                let d = v.right * g.cos() + v.up * g.sin();
                let along = 0.55 + 0.75 * d.dot(dir).abs().powi(2);
                let long =
                    size * along * (0.45 + 0.8 * hash(q + 1)) * (0.6 + 0.4 * smooth(0.0, 0.05, a));
                let w = size * (0.08 + 0.11 * hash(q + 2)) * k;
                strand(
                    &mut self.ink.tris,
                    v,
                    &[
                        at - to * 1.5 - d * 0.05,
                        at - to * 1.5 + d * long * 0.5,
                        at - to * 1.5 + d * long,
                    ],
                    &|u| w * (1.02 - u),
                    &|_| Color::from_rgba(0.003, 0.003, 0.004, 0.96),
                    kind::SCRAP,
                );
            }
        }
        // 2. cracks of light run out of it
        let grow = smooth(-0.02, 0.055, a) * 1.2;
        // a long freeze is not filled with lightning: the bodies are to be seen
        let hold = stop.min(0.10);
        let fade = smooth(hold * 0.8 + 0.02, hold + 0.26, a) * 1.4;
        if fade < 1.39 {
            let n = if big || clash {
                12
            } else {
                5 + (4.0 * p) as u32
            };
            for i in 0..n {
                let q = seed + i * 29;
                let g = (i as f32 + 0.8 * hash(q)) / n as f32 * TAU;
                let d = v.right * g.cos() + v.up * g.sin();
                let long = size * (0.7 + 0.8 * hash(q + 1)) * (0.30 + 1.15 * d.dot(dir).max(0.0));
                crack(
                    &mut self.hot.tris,
                    v,
                    at + to * 0.02,
                    d,
                    long,
                    size * 0.0125,
                    q,
                    2,
                    grow,
                    fade,
                    if i % 3 == 0 { c2 } else { c },
                    0.85,
                );
            }
        }
        if a < 0.10 + stop * 0.5 {
            let q = if self.calm { 0.25 } else { 0.55 };
            let r = size * (0.42 + 0.3 * smooth(0.0, 0.05, a)) * if big { 0.62 } else { 1.0 };
            let e = q * (1.0 - smooth(0.03, 0.10 + stop * 0.5, a));
            let t = Quat::from_axis_angle(to, hash(seed) * 3.0);
            sprite(
                &mut self.hot.tris,
                at + to * 0.05,
                t * v.right * r,
                t * v.up * r,
                rgb(c, e),
                kind::STAR,
            );
        }
        // 3. wet threads and shards; the empty lose scraps of black
        // while the world stands still they creep on
        let t = h.action_age
            + 0.012 * smooth(0.0, 0.1, a)
            + if big || clash {
                0.10 * smooth(0.0, 0.5, a)
            } else {
                0.0
            };
        if grab || t > 1.3 {
            return;
        }
        let spill = if h.hit.blocked {
            0.25
        } else {
            (0.35 + had).min(1.2)
        };
        let n = ((6.0 + 22.0 * p) * spill * if big { 2.6 } else { 1.0 }) as u32;
        for i in 0..n {
            let q = seed + i * 41;
            let g = (hash(q) - 0.5) * 2.4;
            let d = Quat::from_rotation_z(g * (0.55 + 0.5 * hash(q + 1))) * dir
                + vec3(0.0, 0.25, (hash(q + 2) - 0.5) * 1.2);
            let vel = d * (3.0 + 13.0 * p * hash(q + 3) * hash(q + 6) + 3.0 * p);
            let from = h.hit.pos
                + vec3((hash(q + 4) - 0.5) * 0.4, (hash(q + 5) - 0.5) * 0.6, 0.1)
                    * if big { 2.2 } else { 1.0 };
            let life = 0.45 + 0.75 * hash(q + 7);
            if t > life {
                continue;
            }
            let long = 0.05 + 0.13 * hash(q + 8);
            let pts: Vec<Vec3> = (0..=14)
                .map(|j| {
                    let u = (j as f32 / 14.0).powf(1.8);
                    let w = (t - long * u).max(0.0);
                    let mut s = thrown(from, vel, 15.0, w);
                    s += vec3((u * 9.0 + q as f32).sin(), (u * 7.0 + q as f32).cos(), 0.0)
                        * 0.05
                        * u;
                    s.y = s.y.max(if s.x.abs() < EDGE { 0.03 } else { -9.0 });
                    s
                })
                .collect();
            let e = 1.0 - smooth(life * 0.55, life, t);
            let w = 0.014 + 0.020 * hash(q + 9) * (0.5 + p);
            let cc = if hash(q + 10) < 0.35 { c2 } else { c };
            // a heavy head, a thin tail
            let wide = |u: f32| {
                let head = (u / 0.42).min(1.0);
                w * (0.28 * (1.05 - u)
                    + 1.15
                        * (head * std::f32::consts::PI).sin().max(0.0).powf(0.8)
                        * (1.2 - head * 0.5))
                    * smooth(0.0, 0.05, u + 0.01)
                    * (0.3 + 0.7 * e)
            };
            strand(
                &mut self.ink.tris,
                v,
                &pts,
                &|u| wide(u) * 2.0,
                &|u| Color::from_rgba(0.0, 0.0, 0.0, 0.6 * e * (1.0 - u)),
                kind::THREAD,
            );
            strand(
                &mut self.hot.tris,
                v,
                &pts,
                &wide,
                &|u| {
                    rgb(
                        cc,
                        if big && h.frozen { 0.42 } else { 0.75 } * e * (1.0 - 0.7 * u),
                    )
                },
                kind::THREAD,
            );
        }
        let n = ((3.0 + 9.0 * p) * spill * if big { 1.8 } else { 1.0 }) as u32;
        for i in 0..n {
            let q = seed + i * 67 + 5;
            let d = Quat::from_rotation_z((hash(q) - 0.5) * 2.6) * dir + Vec3::Y * 0.3;
            let s = thrown(h.hit.pos, d * (4.0 + 9.0 * hash(q + 1) * p), 11.0, t) + to * 0.2;
            let life = 0.4 + 0.5 * hash(q + 2);
            if t > life {
                continue;
            }
            let g = hash(q + 3) * 6.0 + t * (6.0 + 9.0 * hash(q + 4));
            let (x, y) = (
                v.right * g.cos() + v.up * g.sin(),
                v.up * g.cos() - v.right * g.sin(),
            );
            let r = (0.09 + 0.15 * hash(q + 5)) * (0.7 + 0.7 * p) * (1.0 - t / life * 0.5);
            sliver(
                &mut self.hot.tris,
                s,
                x,
                y,
                r,
                1.2,
                r * 0.11,
                rgb(
                    if i % 2 == 0 { c } else { c2 },
                    0.8 * (1.0 - smooth(life * 0.6, life, t)),
                ),
                kind::SHARD,
            );
        }
        // scraps, more of them the emptier he is
        let n = ((4.0 + 16.0 * p) * (1.25 - had.min(1.0))) as u32 + if big { 8 } else { 2 };
        self.scraps(h.hit.pos, dir * (3.0 + 6.0 * p), t, n, seed + 77, 1.2, v);
    }

    /// Bits of black cloth that turn as they fall.
    #[allow(clippy::too_many_arguments)]
    fn scraps(&mut self, at: Vec3, vel: Vec3, t: f32, n: u32, seed: u32, life: f32, v: &View) {
        for i in 0..n {
            let q = seed + i * 23;
            let life = life * (0.5 + 0.5 * hash(q + 9));
            if t > life {
                continue;
            }
            let d = vec3(hash(q) - 0.5, hash(q + 1) - 0.25, hash(q + 2) - 0.5) * 6.0
                + vel * (0.4 + 0.8 * hash(q + 3));
            let mut p = thrown(
                at + vec3(hash(q + 4) - 0.5, hash(q + 5) - 0.5, 0.2) * 0.4,
                d,
                6.0,
                t,
            );
            p += vec3((t * 7.0 + q as f32).sin(), 0.0, 0.0) * 0.10 * t;
            if p.x.abs() < EDGE {
                p.y = p.y.max(0.03);
            }
            let g = q as f32 + t * (5.0 + 8.0 * hash(q + 6));
            let roll = (t * 9.0 + q as f32).sin();
            let (x, y) = (
                v.right * g.cos() + v.up * g.sin(),
                (v.up * g.cos() - v.right * g.sin()) * (0.35 + 0.65 * roll.abs()),
            );
            let r = 0.07 + 0.13 * hash(q + 7);
            sliver(
                &mut self.ink.tris,
                p,
                x,
                y,
                r,
                0.9,
                r * 0.45,
                Color::from_rgba(0.006, 0.006, 0.007, 1.0 - smooth(life * 0.7, life, t)),
                kind::SCRAP,
            );
        }
    }

    /// The end of a body: every vein leaves it as a thread, and what they held together is scraps.
    fn apart(&mut self, cast: &Cast, x: &Extra, s: &Skin, at: Vec3, a: f32, v: &View) {
        let Some(b) = &s.body else { return };
        let back = b.root + Vec3::Y * 1.0;
        let to = (v.eye - at).normalize();
        let k = cast.models[b.who].height / 2.0;
        let e = 1.0 - (-a * 8.0).exp();
        let end = 1.0 - smooth(0.75, 1.75, a);
        let inward = vec3(-at.x.signum(), -0.12, 0.0);
        for (i, q) in x.threads.iter().enumerate() {
            let seed = i as u32 * 19;
            let life = 0.55 + 1.2 * hash(seed + 8);
            if a > life {
                continue;
            }
            let p: Vec<Vec3> = q.iter().map(|i| s.vertex(*i) - back).collect();
            let mid = p[p.len() / 2];
            let d = (mid.normalize_or(Vec3::Y)
                + vec3(hash(seed) - 0.5, hash(seed + 1) - 0.4, hash(seed + 2) - 0.5) * 1.3
                + inward * 0.75)
                .normalize();
            let far = (2.0 + 13.0 * hash(seed + 3) * hash(seed + 4)) * e;
            let grow = 1.8 + 5.0 * e * (0.4 + hash(seed + 5));
            let turn = Quat::from_axis_angle(to, (hash(seed + 6) - 0.5) * 2.4 * e);
            let g: Vec<Vec3> = p
                .iter()
                .enumerate()
                .map(|(j, r)| {
                    let u = j as f32 / (p.len() - 1) as f32;
                    let curl = vec3(
                        (a * 3.0 + u * 6.0 + seed as f32).sin(),
                        (a * 2.4 + u * 7.0 + seed as f32 * 0.7).cos(),
                        0.0,
                    ) * (0.95 * e * u);
                    at + mid + turn * ((*r - mid) * grow) + d * far * (1.0 - 0.45 * u) + curl
                        - Vec3::Y * (1.1 * a * a)
                })
                .collect();
            let g = curve(
                &g.iter()
                    .step_by(3)
                    .copied()
                    .chain(g.last().copied())
                    .collect::<Vec<_>>(),
                24,
            );
            let fade = 1.0 - smooth(life * 0.5, life, a);
            let c = hue(b.who, if hash(seed + 7) < 0.45 { 1.0 } else { 0.0 }, 0.0);
            let w = k * (0.055 - 0.030 * i as f32 / x.threads.len() as f32);
            strand(
                &mut self.ink.tris,
                v,
                &g,
                &|u| w * 2.0 * (1.1 - u),
                &|_| Color::from_rgba(0.0, 0.0, 0.0, 0.7 * fade),
                kind::THREAD,
            );
            strand(
                &mut self.hot.tris,
                v,
                &g,
                &|u| w * (1.1 - u),
                &|u| rgb(c, 0.85 * fade * (1.0 - 0.5 * u)),
                kind::THREAD,
            );
        }
        // the longest of them come down over the whole place, slowly
        for i in 0..54u32 {
            let q = 9000 + i * 37;
            let x0 = lerp(at.x * 1.05, -at.x * 0.45, hash(q));
            let t = a - 0.10 - 0.35 * hash(q + 1) * ((at.x - x0).abs() / 20.0);
            if t < 0.0 {
                continue;
            }
            let long = 0.7 + 1.5 * hash(q + 2);
            let top =
                lerp(at.y + 0.5, 5.5, ((at.x - x0) / at.x).abs().min(1.0)) + 2.0 * hash(q + 3);
            let y0 = top - t * (4.6 + 2.0 * hash(q + 4));
            let z = lerp(-2.4, 1.6, hash(q + 5));
            let p: Vec<Vec3> = (0..=14)
                .map(|j| {
                    let u = j as f32 / 14.0;
                    vec3(
                        x0 + 0.34 * (u * 4.0 + a * 2.6 + q as f32).sin() * (0.4 + u),
                        (y0 + u * long).max(0.03),
                        z,
                    )
                })
                .collect();
            let fade = smooth(0.0, 0.2, t) * (1.0 - smooth(1.1, 1.85, a));
            let c = hue(b.who, if hash(q + 6) < 0.45 { 1.0 } else { 0.0 }, 0.0);
            strand(
                &mut self.hot.tris,
                v,
                &p,
                &|u| 0.026 * ((u * 1.9).min(1.0) * 3.1).sin().max(0.12) * (1.1 - 0.6 * u),
                &|u| rgb(c, 0.75 * fade * (1.0 - 0.7 * u)),
                kind::THREAD,
            );
        }
        let c = hue(b.who, 0.0, 0.0);
        let c2 = hue(b.who, 1.0, 0.0);
        // the border it was torn on
        let grow = smooth(0.0, 0.16, a) * 1.2;
        let fade = smooth(0.18, 0.75, a) * 1.4;
        for i in 0..7u32 {
            let g = (i as f32 + 0.8 * hash(i + 900)) / 7.0 * TAU;
            let d = v.right * g.cos() + v.up * g.sin();
            let long = (3.4 + 4.0 * hash(i + 901)) * (0.7 + 1.5 * d.dot(inward).max(0.0));
            crack(
                &mut self.hot.tris,
                v,
                at,
                d,
                long,
                0.06,
                i * 57 + 40,
                2,
                grow,
                fade,
                if i % 3 == 0 { c2 } else { c },
                0.9,
            );
        }
        let k = 1.0 - smooth(0.12, 0.40, a);
        if k > 0.0 {
            for i in 0..19u32 {
                let q = i * 3 + (a * 24.0) as u32 * 7;
                let g = (i as f32 + 0.6 * hash(q)) / 19.0 * TAU;
                let d = v.right * g.cos() + v.up * g.sin();
                let long = (3.0 + 4.0 * hash(q + 1)) * (0.5 + 0.5 * smooth(0.0, 0.07, a));
                strand(
                    &mut self.ink.tris,
                    v,
                    &[at, at + d * long * 0.5, at + d * long],
                    &|u| 0.26 * k * (1.02 - u),
                    &|_| Color::from_rgba(0.002, 0.002, 0.003, 0.95),
                    kind::SCRAP,
                );
            }
            let r = 3.6 * if self.calm { 0.6 } else { 1.0 };
            sprite(
                &mut self.hot.tris,
                at + to * 0.1,
                v.right * r,
                v.up * r,
                rgb(c, 0.75 * k * k),
                kind::STAR,
            );
        }
        sprite(
            &mut self.hot.tris,
            at,
            v.right * 6.0,
            v.up * 6.0,
            rgb(c, 0.10 * end * (-a * 2.0).exp()),
            kind::SOFT,
        );
        for i in 0..5 {
            self.scraps(
                at,
                inward * 4.0 + vec3((i as f32 - 2.0) * 1.6, 2.0, 0.0),
                a * 0.8,
                16,
                4000 + i * 400,
                1.9,
                v,
            );
        }
        for i in 0..30u32 {
            let q = 7000 + i * 31;
            let d = vec3(hash(q) - 0.5, hash(q + 1) - 0.35, 0.0) * 22.0 + inward * 5.0;
            let p = thrown(at, d, 7.0, a);
            let life = 0.7 + 0.8 * hash(q + 2);
            if a > life {
                continue;
            }
            let g = hash(q + 3) * 6.0 + a * 7.0;
            let (x, y) = (
                v.right * g.cos() + v.up * g.sin(),
                v.up * g.cos() - v.right * g.sin(),
            );
            let r = 0.18 + 0.30 * hash(q + 5);
            sliver(
                &mut self.hot.tris,
                p,
                x,
                y,
                r,
                1.2,
                r * 0.11,
                rgb(
                    if i % 2 == 0 { c } else { c2 },
                    0.8 * (1.0 - smooth(life * 0.5, life, a)),
                ),
                kind::SHARD,
            );
        }
    }

    /// Wet dust: a few curls of pale haze along the ground.
    fn dust(&mut self, at: Vec3, a: f32, p: f32, seed: u32, v: &View) {
        let life = 0.35 + 0.4 * p;
        if a > life || at.y < -0.5 {
            return;
        }
        let e = 1.0 - (-a * 7.0).exp();
        let n = 3 + (9.0 * p) as u32;
        for i in 0..n {
            let q = seed + i * 13;
            let g = if i % 2 == 0 { 1.0 } else { -1.0 };
            let far = g * (0.2 + (0.5 + 1.8 * p) * hash(q)) * e;
            let o = at
                + vec3(
                    far,
                    0.03 + 0.25 * p * e * hash(q + 1),
                    0.3 + 0.8 * (hash(q + 2) - 0.3),
                );
            let r = (0.10 + 0.30 * p * hash(q + 3)) * (0.4 + 0.8 * e);
            let c: Vec<Vec3> = (0..=12)
                .map(|j| {
                    let u = j as f32 / 12.0;
                    let t = u * 4.6;
                    o + vec3(
                        g * t.cos() * r * (1.0 - 0.6 * u) * 1.6,
                        t.sin().abs() * r * (1.0 - 0.5 * u),
                        0.0,
                    )
                })
                .collect();
            let fade = 1.0 - a / life;
            strand(
                &mut self.ink.tris,
                v,
                &c,
                &|u| r * 0.20 * (u * 3.1).sin() * fade,
                &|_| Color::from_rgba(0.42, 0.44, 0.33, 0.22 * fade),
                kind::THREAD,
            );
            sprite(
                &mut self.ink.tris,
                o + Vec3::Y * r * 0.4,
                v.right * r * 2.2,
                v.up * r * 1.1,
                Color::from_rgba(0.30, 0.32, 0.23, 0.22 * fade),
                kind::SOFT,
            );
        }
    }

    /// Moths, everywhere. The more light somebody has, the more of them come.
    fn moths(&mut self, skins: &[Skin], cast: &Cast, v: &View, t: f32) {
        for i in 0..64u32 {
            let near = i < 16;
            let base = vec3(
                lerp(-13.0, 13.0, hash(i)),
                lerp(-1.0, 8.5, hash(i + 100)),
                if near {
                    lerp(2.0, 4.5, hash(i + 200))
                } else {
                    lerp(-12.0, 0.8, hash(i + 200))
                },
            );
            let s = 0.35 + 0.4 * hash(i + 300);
            let o = hash(i + 400) * TAU;
            let mut p = base
                + vec3(
                    (t * s + o).sin() * 1.6 + 0.35 * (t * 3.7 * s + o).sin(),
                    (t * s * 1.3 + o * 2.0).cos() * 0.9 + 0.2 * (t * 5.3 * s + o).sin(),
                    (t * s * 0.8 + o).cos(),
                );
            let mut lit = 0.0;
            let mut c = [0.0; 3];
            if let Some(q) = skins.get((i % 2) as usize)
                && let Some(b) = q.body.as_ref().filter(|b| !b.gone)
                && !near
            {
                let come = (0.45 * smooth(0.6, 1.1, b.fill) + 0.55 * q.wight)
                    * smooth(0.1, 0.9, hash(i + 500) + q.wight);
                let m = &cast.models[b.who];
                let mid = q.heart(m);
                let g = o + t * (1.6 + 1.6 * hash(i + 600)) * if i % 4 < 2 { 1.0 } else { -1.0 };
                let r = m.height * (0.7 + 0.9 * hash(i + 700));
                let round = mid
                    + vec3(
                        g.cos() * r,
                        0.5 + 0.9 * (g * 1.7 + o).sin(),
                        g.sin() * r * 0.6,
                    );
                p = p.lerp(round, come);
                lit = come;
                c = hue(b.who, 0.0, q.wight);
            }
            let r = if near {
                0.10
            } else {
                0.045 + 0.035 * hash(i + 800)
            };
            let flap = (t * (19.0 + 6.0 * hash(i + 900)) + o).sin();
            let tilt = Quat::from_axis_angle((v.eye - p).normalize(), 0.8 * (t * 1.9 + o).sin());
            let (rt, up) = (tilt * v.right, tilt * v.up);
            let deep = smooth(-1.0, -12.0, p.z);
            for g in [-1.0f32, 1.0] {
                let out = rt * g * (0.25 + 0.75 * flap.abs()) + up * 0.25;
                let k = lerp(0.012, 0.09, deep);
                sprite(
                    &mut self.ink.tris,
                    p + out * r * 0.8,
                    out * r * g,
                    up * r,
                    Color::from_rgba(
                        k + c[0] * lit * 0.10,
                        k + c[1] * lit * 0.10,
                        k * 0.8 + c[2] * lit * 0.10,
                        0.92,
                    ),
                    kind::WING,
                );
                if lit > 0.05 {
                    sprite(
                        &mut self.hot.tris,
                        p + out * r * 0.8,
                        out * r * 0.9 * g,
                        up * r * 0.9,
                        rgb(c, 0.12 * lit),
                        kind::WING,
                    );
                }
            }
        }
    }
}
