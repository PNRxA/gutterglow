//! Tubes, their metal and rubber, bulbs, and the light in the air round them.
use crate::kit::{Layer, Tris};
use godot::builtin::Color;
use gutterglow_stage::Vec3;

pub const GLASS: f32 = 0.0;
pub const METAL: f32 = 1.0;
pub const RUBBER: f32 = 2.0;
pub const BULB: f32 = 3.0;

/// What the camera is, for sizes in pixels.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    /// metres a pixel is wide, one metre away
    pub px: f32,
}
impl View {
    pub fn pixel(&self, p: Vec3) -> f32 {
        self.px * p.distance(self.eye)
    }
    pub fn back(&self) -> Vec3 {
        self.right.cross(self.up)
    }
}

/// `a` holds light up to 2.
pub fn tint(h: [f32; 3], a: f32) -> Color {
    Color::from_rgba(h[0], h[1], h[2], (a * 0.5).clamp(0.0, 1.0))
}

pub struct Air<'a> {
    pub tris: &'a mut Tris,
    pub view: View,
}

const SIDES: usize = 8;

/// A tube along `p`. `lit` gives the light by the share of the way.
pub fn tube(
    l: &mut Tris,
    p: &[Vec3],
    r: f32,
    h: [f32; 3],
    kind: f32,
    v: &View,
    lit: impl Fn(f32) -> f32,
) {
    if p.len() < 2 {
        return;
    }
    let total = super::sign::length(p).max(1e-4);
    let mut way = 0.0;
    let dir = |i: usize| {
        let (a, b) = (p[i.saturating_sub(1)], p[(i + 1).min(p.len() - 1)]);
        (b - a).normalize_or(Vec3::Y)
    };
    let mut n = dir(0).any_orthonormal_vector();
    let first = l.v.len() as i32;
    for i in 0..p.len() {
        if i > 0 {
            way += p[i].distance(p[i - 1]);
        }
        let d = dir(i);
        n = (n - d * d.dot(n)).normalize_or(d.any_orthonormal_vector());
        let m = d.cross(n);
        // never thinner than the picture can show
        let r = r.max(v.pixel(p[i]) * 0.95);
        let c = tint(h, lit(way / total));
        for k in 0..SIDES {
            let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
            let q = n * a.cos() + m * a.sin();
            l.vertex(p[i] + q * r, q, c, (way, kind));
        }
    }
    let s = SIDES as i32;
    for i in 0..p.len() as i32 - 1 {
        for k in 0..s {
            let (a, b) = (first + i * s + k, first + i * s + (k + 1) % s);
            l.i.extend([a, b + s, b, a, a + s, b + s]);
        }
    }
    for (e, d) in [(0, -dir(0)), (p.len() - 1, dir(p.len() - 1))] {
        let c = l.c[(first + e as i32 * s) as usize];
        let m = l.vertex(p[e] + d * r * 0.6, d, c, (way, kind));
        let o = first + e as i32 * s;
        for k in 0..s {
            let (a, b) = (o + k, o + (k + 1) % s);
            if e == 0 {
                l.i.extend([m, a, b]);
            } else {
                l.i.extend([m, b, a]);
            }
        }
    }
}

/// The piece of a line between two lengths along it.
pub fn part(p: &[Vec3], a: f32, b: f32) -> Vec<Vec3> {
    let mut out = vec![];
    let mut way = 0.0;
    for w in p.windows(2) {
        let d = w[0].distance(w[1]);
        let (s, e) = (way, way + d);
        if e > a && s < b && d > 1e-6 {
            if out.is_empty() {
                out.push(w[0].lerp(w[1], ((a - s) / d).clamp(0.0, 1.0)));
            }
            out.push(w[0].lerp(w[1], ((b - s) / d).clamp(0.0, 1.0)));
        }
        way = e;
    }
    out
}

/// Caps with electrodes, clamps, painted joints: what makes a bent tube a piece of a sign.
pub fn fittings(l: &mut Tris, p: &[Vec3], r: f32, seed: u32, v: &View) {
    let total = super::sign::length(p);
    if total < 0.05 {
        return;
    }
    let off = |_: f32| 0.0;
    let grey = [0.3, 0.3, 0.33];
    let back = v.back();
    for (a, b) in [(0.0, 0.034), (total - 0.034, total)] {
        let q = part(p, a, b);
        tube(l, &q, r * 1.45, grey, RUBBER, v, off);
        // the wire goes back into the body
        if let (Some(s), Some(e)) = (q.first(), q.last()) {
            let end = if a == 0.0 { *s } else { *e };
            tube(l, &[end, end - back * 0.05], r * 0.5, grey, RUBBER, v, off);
        }
    }
    let n = (total / 0.62) as usize;
    for i in 1..=n {
        let h = gutterglow_stage::ease::hash(seed * 31 + i as u32);
        let at = total * (i as f32 - 0.25 + 0.5 * h) / (n as f32 + 0.5);
        if h > 0.80 {
            // a stretch painted black
            tube(
                l,
                &part(p, at - 0.022, at + 0.022),
                r * 1.08,
                grey,
                RUBBER,
                v,
                off,
            );
        } else {
            tube(
                l,
                &part(p, at - 0.005, at + 0.005),
                r * 1.28,
                grey,
                METAL,
                v,
                off,
            );
        }
    }
}

pub fn bulb(l: &mut Tris, at: Vec3, r: f32, h: [f32; 3], lit: f32) {
    let c = tint(h, lit);
    let (nu, nv) = (7usize, 4usize);
    let first = l.v.len() as i32;
    for j in 0..=nv {
        let b = j as f32 / nv as f32 * std::f32::consts::PI;
        for i in 0..nu {
            let a = i as f32 / nu as f32 * std::f32::consts::TAU;
            let d = Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin());
            l.vertex(at + d * r, d, c, (0.0, BULB));
        }
    }
    let n = nu as i32;
    for j in 0..nv as i32 {
        for i in 0..n {
            let (a, b) = (first + j * n + i, first + j * n + (i + 1) % n);
            l.i.extend([a, b + n, b, a, a + n, b + n]);
        }
    }
}

impl Air<'_> {
    fn quad(&mut self, p: [Vec3; 4], c: [Color; 4], uv: [(f32, f32); 4]) {
        let k: Vec<i32> = (0..4)
            .map(|i| self.tris.vertex(p[i], Vec3::Z, c[i], uv[i]))
            .collect();
        self.tris.i.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }
    /// A band that faces the camera. `kind` 0: soft halo, 1: crisp line of light.
    pub fn band(
        &mut self,
        p: &[Vec3],
        w: f32,
        h: [f32; 3],
        kind: f32,
        toward: f32,
        lit: impl Fn(f32) -> f32,
    ) {
        if p.len() < 2 {
            return;
        }
        // a wide band must not fold over itself in a bend: fewer places, further apart; and it ends softly
        let mut q: Vec<(Vec3, f32)> = vec![];
        let n = p.len() - 1;
        let gap = if kind < 0.5 { w * 0.6 } else { 0.0 };
        for (i, a) in p.iter().enumerate() {
            if i == 0 || i == n || q.last().is_none_or(|b| b.0.distance(*a) > gap) {
                q.push((*a, lit(i as f32 / n as f32)));
            }
        }
        if kind < 0.5 {
            let e = q.len() - 1;
            let (a, b) = (
                (q[0].0 - q[1].0).normalize_or_zero(),
                (q[e].0 - q[e - 1].0).normalize_or_zero(),
            );
            q.insert(0, (q[0].0 + a * w * 0.7, 0.0));
            q.push((q[e + 1].0 + b * w * 0.7, 0.0));
        }
        let p = q;
        let n = p.len() - 1;
        let mut last: Option<[i32; 2]> = None;
        for i in 0..=n {
            let d = p[(i + 1).min(n)].0 - p[i.saturating_sub(1)].0;
            let (p, k) = p[i];
            let to = (self.view.eye - p).normalize();
            let s = d.cross(to).normalize_or_zero();
            let w = w.max(self.view.pixel(p) * 1.1);
            let c = tint(h, k);
            let q = p + to * toward;
            let a = self.tris.vertex(q - s * w, Vec3::Z, c, (kind, -1.0));
            let b = self.tris.vertex(q + s * w, Vec3::Z, c, (kind, 1.0));
            if let Some([x, y]) = last {
                self.tris.i.extend([x, y, b, x, b, a]);
            }
            last = Some([a, b]);
        }
    }
    /// The surface between two moments of a line; `a`, `b` give the light of each point.
    pub fn sheet(&mut self, p: &[Vec3], q: &[Vec3], h: [f32; 3], a: &[f32], b: &[f32]) {
        for i in 0..p.len().min(q.len()) - 1 {
            if a[i] + a[i + 1] + b[i] + b[i + 1] < 0.004 {
                continue;
            }
            self.quad(
                [p[i], p[i + 1], q[i + 1], q[i]],
                [
                    tint(h, a[i]),
                    tint(h, a[i + 1]),
                    tint(h, b[i + 1]),
                    tint(h, b[i]),
                ],
                [(2.0, 0.0); 4],
            );
        }
    }
    /// A soft round glow.
    pub fn glow(&mut self, at: Vec3, r: f32, h: [f32; 3], lit: f32) {
        let (x, y) = (self.view.right * r, self.view.up * r);
        self.quad(
            [at - x - y, at + x - y, at + x + y, at - x + y],
            [tint(h, lit); 4],
            [(3.0, -1.0), (4.0, -1.0), (4.0, 1.0), (3.0, 1.0)],
        );
    }
}

/// The layers effects are drawn into.
pub struct Layers {
    /// solid: tubes, bulbs, broken glass
    pub glass: Layer,
    /// added: halos, trails, sparks
    pub air: Layer,
    /// dust and smoke
    pub puff: Layer,
}
