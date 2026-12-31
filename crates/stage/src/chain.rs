//! Scarves, tails, cables, cloaks: points on strings, stepped at a fixed rate in the world.
use crate::body::arc;
use crate::mesh::Model;
use glam::{Affine3A, Mat3A, Vec3A, vec3a};

struct Chain {
    first: usize,
    count: usize,
    parent: usize,
    stiff: f32,
    drag: f32,
    gravity: f32,
    lift: f32,
    radius: f32,
    wing: Option<Vec3A>,
    /// next chain of the same sheet
    mate: Option<usize>,
    /// from joint to joint at rest
    seg: Vec<Vec3A>,
    len: Vec<f32>,
    gap: Vec<f32>,
    p: Vec<Vec3A>,
    /// where they were before the step, and their speed
    q: Vec<Vec3A>,
    v: Vec<Vec3A>,
}

pub struct Chains {
    all: Vec<Chain>,
    rest: Vec<Vec3A>,
    /// spheres that cloth stays out of: bone, offset at rest, radius
    solid: Vec<(usize, Vec3A, f32)>,
    ready: bool,
    t: f32,
}

pub struct Air {
    pub wind: Vec3A,
    /// height of the ground under the fighter, or far below
    pub floor: f32,
    /// spread of a cloak
    pub wing: f32,
}

impl Chains {
    pub fn new(m: &Model) -> Self {
        let rest: Vec<Vec3A> = (0..m.bones.len()).map(|i| m.rest(i)).collect();
        let mut all: Vec<Chain> = m
            .chains
            .iter()
            .map(|c| {
                let seg: Vec<Vec3A> = (1..c.count)
                    .map(|i| rest[c.first + i] - rest[c.first + i - 1])
                    .collect();
                Chain {
                    first: c.first,
                    count: c.count,
                    parent: m.bone(&c.parent),
                    stiff: c.stiff,
                    drag: c.drag,
                    gravity: c.gravity,
                    lift: c.lift,
                    radius: c.radius,
                    wing: c.wing.map(Vec3A::from_array),
                    mate: None,
                    len: seg.iter().map(|s| s.length()).collect(),
                    seg,
                    gap: vec![],
                    p: vec![Vec3A::ZERO; c.count],
                    q: vec![Vec3A::ZERO; c.count],
                    v: vec![Vec3A::ZERO; c.count],
                }
            })
            .collect();
        for i in 0..all.len().saturating_sub(1) {
            if m.chains[i].sheet.is_some() && m.chains[i].sheet == m.chains[i + 1].sheet {
                all[i].mate = Some(i + 1);
                all[i].gap = (0..all[i].count)
                    .map(|j| (rest[all[i].first + j] - rest[all[i + 1].first + j]).length())
                    .collect();
            }
        }
        let b = |n: &str| m.bone(n);
        let w = (rest[b("ruparm")].z - rest[b("luparm")].z) * 0.5;
        let solid = vec![
            (b("chest"), vec3a(0.0, w * 0.45, 0.0), w * 0.85),
            (b("spine"), Vec3A::ZERO, w * 0.7),
            (b("pelvis"), Vec3A::ZERO, w * 0.72),
        ];
        Self {
            all,
            rest,
            solid,
            ready: false,
            t: 0.0,
        }
    }

    /// Forget all movement; the next step starts hanging.
    pub fn reset(&mut self) {
        self.ready = false;
    }

    /// `world` maps the fighter's space to the world (mirrored if it looks left); `bones` in the fighter's space.
    pub fn step(&mut self, world: &Affine3A, bones: &[Affine3A], air: &Air, dt: f32) {
        self.t += dt;
        let rest = &self.rest;
        let solid: Vec<(Vec3A, f32)> = self
            .solid
            .iter()
            .map(|(b, o, r)| (world.transform_point3a(bones[*b].transform_point3a(*o)), *r))
            .collect();
        let sub = if self.ready { 2 } else { 240 };
        let h = if self.ready {
            dt / sub as f32
        } else {
            1.0 / 240.0
        };
        for c in &mut self.all {
            let par = *world * bones[c.parent];
            c.p[0] = par.transform_point3a(rest[c.first] - rest[c.parent]);
            if !self.ready {
                for i in 1..c.count {
                    c.p[i] = c.p[i - 1] + par.matrix3 * c.seg[i - 1];
                }
                c.v.fill(Vec3A::ZERO);
            }
        }
        for s in 0..sub {
            let time = self.t + s as f32 * h;
            for (ci, c) in self.all.iter_mut().enumerate() {
                let par = *world * bones[c.parent];
                let wing = if c.wing.is_some() { air.wing } else { 0.0 };
                let keep = (-c.drag * h).exp();
                c.q.clone_from(&c.p);
                for i in 1..c.count {
                    let v = c.v[i];
                    let rel = v - air.wind;
                    let mut nv = air.wind + rel * keep;
                    nv.y -= 9.81 * 1.6 * c.gravity * (1.0 - 0.7 * wing) * h;
                    let d = (c.p[i] - c.p[i - 1]).normalize_or(-Vec3A::Y);
                    if c.lift > 0.0 {
                        // cloth ripples across the stream
                        let across = vec3a(-d.y, d.x, 0.0);
                        let sp = rel.length().min(9.0);
                        let f = (time * (7.0 + sp) - i as f32 * 0.95 + ci as f32 * 1.7).sin();
                        nv += across * (f * sp * c.lift * 5.5 * h);
                        nv.z += (time * 5.1 - i as f32 * 0.7).sin() * sp * c.lift * 1.5 * h;
                    }
                    c.p[i] += nv * h;
                    // towards the shape it was made in
                    let mut seg = c.seg[i - 1];
                    let mut k = c.stiff;
                    if let Some(w) = c.wing {
                        let curl = (i - 1) as f32 / c.count as f32;
                        let to =
                            (w - Vec3A::Y * (curl * curl * 0.9)).normalize() * c.len[i - 1] * 1.12;
                        seg = seg.lerp(to, wing);
                        k = k.max(wing * 0.55);
                    }
                    let to = c.p[i - 1] + par.matrix3 * seg;
                    let k = 1.0 - (1.0 - k.min(0.95)).powf(h * 60.0);
                    c.p[i] = c.p[i].lerp(to, k);
                }
                for _ in 0..6 {
                    for i in 1..c.count {
                        let d = c.p[i] - c.p[i - 1];
                        let e = d * (1.0 - c.len[i - 1] / d.length().max(1e-5));
                        if i == 1 {
                            c.p[1] -= e;
                        } else {
                            c.p[i - 1] += e * 0.45;
                            c.p[i] -= e * 0.55;
                        }
                    }
                    c.p[0] = par.transform_point3a(rest[c.first] - rest[c.parent]);
                }
                if c.radius > 0.0 {
                    for i in 2..c.count {
                        for (o, r) in &solid {
                            let d = c.p[i] - *o;
                            let l = d.length();
                            if l < *r {
                                c.p[i] = *o + d * (*r / l.max(1e-4));
                            }
                        }
                    }
                }
                for i in 1..c.count {
                    if c.p[i].y < air.floor + c.radius * 0.4 && c.p[i].y > air.floor - 0.4 {
                        c.p[i].y = air.floor + c.radius * 0.4;
                        c.q[i] = c.q[i].lerp(c.p[i], 0.3);
                    }
                    c.v[i] = ((c.p[i] - c.q[i]) / h).clamp_length_max(26.0);
                }
            }
            for i in 0..self.all.len() {
                if let Some(j) = self.all[i].mate {
                    let (a, b) = self.all.split_at_mut(j);
                    let (a, b) = (&mut a[i], &mut b[0]);
                    for k in 1..a.count {
                        let d = b.p[k] - a.p[k];
                        let l = d.length().max(1e-5);
                        let max = a.gap[k] * (1.0 + 1.6 * air.wing);
                        if l > max {
                            let e = d * ((1.0 - max / l) * 0.5);
                            a.p[k] += e;
                            b.p[k] -= e;
                        }
                    }
                }
            }
        }
        self.ready = true;
    }

    /// Write the chain bones into `bones`.
    pub fn write(&self, world: &Affine3A, bones: &mut [Affine3A]) {
        let inv = world.inverse();
        for (n, c) in self.all.iter().enumerate() {
            let mut r: Mat3A = bones[c.parent].matrix3;
            for i in 0..c.count {
                let p = inv.transform_point3a(c.p[i]);
                if i + 1 < c.count {
                    let d = inv.transform_point3a(c.p[i + 1]) - p;
                    r = arc(r * c.seg[i], d) * r;
                    if c.lift > 0.0 && c.wing.is_none() {
                        // ribbons turn a little, broad and narrow
                        let a = (self.t * 3.1 - i as f32 * 0.8 + n as f32 * 2.0).sin() * 0.16;
                        r = Mat3A::from_axis_angle(d.normalize_or(Vec3A::Y).into(), a) * r;
                    }
                }
                bones[c.first + i] = Affine3A {
                    matrix3: r,
                    translation: p,
                };
            }
        }
    }
}
