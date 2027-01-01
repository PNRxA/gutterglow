//! What each fighter becomes. A form is asked for three things: the build in overdraft and as a wight (`shape`), where the
//! bones go (`bones`), and what grows out of the body (`grow`). It knows nothing of a film or a level, only `State`.
mod brunt;
mod fray;
mod imago;
mod vane;

use godot::builtin::Color;
use gutterglow_stage::ease::{hash, smooth};
use gutterglow_stage::mesh::Model;
use gutterglow_stage::show::{Body, Frame};
use gutterglow_stage::{Affine3A, Mat3A, Vec3, Vec3A, vec3a};

use super::figure::{Rgb, Skin, gone, jerk};
use super::fx::{View, strand};
use crate::kit::Tris;
use crate::style::Shape;

/// What a form goes by; everything in the fighter's own space (looks to +x, feet at 0).
#[derive(Clone, Copy)]
pub struct State {
    pub over: f32,
    pub wight: f32,
    /// seconds since it was first whole
    pub held: f32,
    pub t: f32,
    /// its own attack, 0..1, and whom it is for
    pub act: f32,
    pub aim: Vec3A,
    pub root: Vec3A,
    pub facing: f32,
    /// the blow is landing: no twitching now
    pub steady: bool,
    /// 0 alive; rises to 1 while an empty shape left behind comes down
    pub ghost: f32,
}
impl State {
    pub fn new(f: &Frame, b: &Body, i: usize) -> Self {
        let (over, wight) = gone(f, b);
        Self {
            over,
            wight,
            held: b.held,
            t: f.t,
            act: b.act,
            aim: b.world.inverse().transform_point3a(b.aim.into()),
            root: b.root.into(),
            facing: b.facing,
            steady: f
                .hits
                .iter()
                .any(|h| h.hit.kind == gutterglow_stage::fight::Kind::Smash && h.hit.attacker == i),
            ghost: 0.0,
        }
    }
    /// Progress of the attack between two of its marks.
    pub fn on(&self, a: f32, b: f32) -> f32 {
        smooth(a, b, self.act)
    }
}

pub trait Form: Sync {
    fn shape(&self, s: &State) -> Shape;
    /// Moves the bones of a body that has been posed and given its shape.
    fn bones(&self, m: &Model, b: &mut Vec<Affine3A>, s: &State);
    /// Whatever is not in the mesh. Only called while something of the wight is there.
    fn grow(&self, _m: &Model, _skin: &Skin, _s: &State, _g: &mut Growth) {}
    /// Threads between the fingers, shards and rays about the head: the marionette's.
    fn strings(&self) -> bool {
        false
    }
    /// Whether the sign on the body still burns on the wight.
    fn sign(&self) -> f32 {
        1.0
    }
    /// Veins that stand off the skin, 0..1.
    fn loose(&self) -> f32 {
        0.6
    }
}

/// Of Vane, Brunt, Imago, Fray.
pub fn of(who: usize) -> &'static dyn Form {
    [
        &vane::Gallows as &dyn Form,
        &brunt::Puppet,
        &imago::Moult,
        &fray::Spine,
    ][who]
}

fn mix(a: &Shape, b: &Shape, t: f32) -> Shape {
    let f = |x: f32, y: f32| x + (y - x) * t;
    let g = |x: [f32; 2], y: [f32; 2]| [f(x[0], y[0]), f(x[1], y[1])];
    Shape {
        arm: g(a.arm, b.arm),
        fore: g(a.fore, b.fore),
        hand: g(a.hand, b.hand),
        finger: g(a.finger, b.finger),
        neck: f(a.neck, b.neck),
        head: f(a.head, b.head),
        torso: f(a.torso, b.torso),
        leg: f(a.leg, b.leg),
        thin: f(a.thin, b.thin),
        cloth: f(a.cloth, b.cloth),
        strips: f(a.strips, b.strips),
        reach: f(a.reach, b.reach),
        claw: f(a.claw, b.claw),
    }
}

// --- bones ------------------------------------------------------------------------------------------------------------

fn axis(a: Vec3A, d: f32) -> Mat3A {
    Mat3A::from_axis_angle(a.normalize_or(Vec3A::Y).into(), d.to_radians())
}
fn frame(a: Vec3A, h: Vec3A) -> Mat3A {
    let a = a.normalize_or(Vec3A::X);
    let h = (h - a * a.dot(h)).normalize_or(a.any_orthonormal_vector());
    Mat3A::from_cols(a, h.cross(a), h)
}
/// Turns bone `i` and all that hangs on it.
fn turn(m: &Model, b: &mut [Affine3A], i: usize, about: Vec3A, r: Mat3A) {
    let mut on = vec![false; b.len()];
    on[i] = true;
    for k in 0..b.len() {
        let p = m.bones[k].parent;
        if p >= 0 && on[p as usize] {
            on[k] = true;
        }
        if on[k] {
            b[k] = Affine3A {
                matrix3: r * b[k].matrix3,
                translation: about + r * (b[k].translation - about),
            };
        }
    }
}

/// How a hand is held: knuckles and finger ends bent (degrees), fanned out, length of the fingers, size.
#[derive(Clone, Copy)]
struct Grip {
    base: f32,
    hook: f32,
    fan: f32,
    long: f32,
    size: f32,
}

/// Sets a skeleton joint by joint, whatever its pose was: limbs as long as they have to be.
struct Doll<'a> {
    m: &'a Model,
    b: Vec<Affine3A>,
    old: &'a [Affine3A],
    /// cloth and tails that have been put somewhere by hand
    set: Vec<bool>,
}
impl<'a> Doll<'a> {
    fn new(m: &'a Model, old: &'a [Affine3A]) -> Self {
        Self {
            m,
            b: old.to_vec(),
            old,
            set: vec![false; m.chains.len()],
        }
    }
    fn i(&self, n: &str) -> usize {
        self.m.bone(n)
    }
    fn rest(&self, n: &str) -> Vec3A {
        self.m.rest(self.i(n))
    }
    /// Bone `n` from `p` along `dir`; `next` is the joint it runs to, `h0` and `h` fix its roll at rest and now.
    #[allow(clippy::too_many_arguments)]
    fn bone(
        &mut self,
        n: &str,
        next: &str,
        p: Vec3A,
        dir: Vec3A,
        h0: Vec3A,
        h: Vec3A,
        long: f32,
        thin: f32,
    ) {
        let d = (self.rest(next) - self.rest(n)).normalize_or(Vec3A::Y);
        let r = frame(dir, h) * frame(d, h0).transpose();
        let i = self.i(n);
        self.b[i] = Affine3A {
            matrix3: r * gutterglow_stage::body::along(d, long, thin),
            translation: p,
        };
    }
    /// A joint that goes along with another, as it did at rest.
    fn ride(&self, n: &str, on: &str) -> Vec3A {
        self.b[self.i(on)].transform_point3a(self.rest(n) - self.rest(on))
    }
    /// Pelvis, spine, chest, neck and head joints; `front` is where the chest looks.
    fn trunk(&mut self, p: [Vec3A; 5], front: [Vec3A; 2], thin: f32, neck: f32) {
        let n = ["pelvis", "spine", "chest", "neck", "head"];
        for k in 0..4 {
            let long = (self.rest(n[k + 1]) - self.rest(n[k])).length().max(0.01);
            let d = p[k + 1] - p[k];
            let w = if k == 3 { neck } else { thin };
            let f = front[0].lerp(front[1], k as f32 / 3.0);
            self.bone(n[k], n[k + 1], p[k], d, Vec3A::X, f, d.length() / long, w);
        }
    }
    fn head(&mut self, p: Vec3A, look: Vec3A, up: Vec3A, size: f32) {
        let i = self.i("head");
        let f = look.normalize_or(Vec3A::X);
        let s = f.cross(up).normalize_or(Vec3A::Z);
        self.b[i] = Affine3A {
            matrix3: Mat3A::from_cols(f, s.cross(f), s) * size,
            translation: p,
        };
    }
    fn two(from: Vec3A, to: Vec3A, a: f32, b: f32, bend: Vec3A) -> (Vec3A, Vec3A, f32) {
        let v = to - from;
        let d = v.length().max(0.02);
        // longer, if it has to be
        let k = (d / ((a + b) * 0.995)).max(1.0);
        let (a, b) = (a * k, b * k);
        let u = v / d;
        let o = (bend - u * u.dot(bend)).normalize_or(u.any_orthonormal_vector());
        let c = ((a * a + d * d - b * b) / (2.0 * a * d)).clamp(-1.0, 1.0);
        (from + (u * c + o * (1.0 - c * c).sqrt()) * a, o, k)
    }
    /// Shoulder rides on the chest; the hand goes to `to`, the elbow towards `bend`.
    fn arm(&mut self, s: &str, to: Vec3A, bend: Vec3A, long: [f32; 2], thin: f32) {
        let [c, u, f, h] = ["clav", "uparm", "fore", "hand"].map(|n| format!("{s}{n}"));
        let p = self.ride(&c, "chest");
        let ch = self.b[self.i("chest")].matrix3;
        let r = Mat3A::from_cols(
            ch.x_axis.normalize_or(Vec3A::X),
            ch.y_axis.normalize_or(Vec3A::Y),
            ch.z_axis.normalize_or(Vec3A::Z),
        );
        let i = self.i(&c);
        self.b[i] = Affine3A {
            matrix3: r,
            translation: p,
        };
        let sh = self.ride(&u, &c);
        let la = (self.rest(&f) - self.rest(&u)).length();
        let lb = (self.rest(&h) - self.rest(&f)).length();
        let (el, o, k) = Self::two(sh, to, la * long[0], lb * long[1], bend);
        self.bone(&u, &f, sh, el - sh, -Vec3A::X, o, long[0] * k, thin);
        self.bone(&f, &h, el, to - el, -Vec3A::X, o, long[1] * k, thin);
        let i = self.i(&h);
        self.b[i].translation = to;
    }
    /// The hand points along `dir`, the thumb to `thumb`.
    fn hand(&mut self, s: &str, dir: Vec3A, thumb: Vec3A, g: Grip) {
        let side = if s == "r" { 1.0 } else { -1.0 };
        let h = self.i(&format!("{s}hand"));
        let line = (self.rest(&format!("{s}hand")) - self.rest(&format!("{s}fore"))).normalize();
        let hr = frame(dir, thumb) * frame(line, Vec3A::X).transpose();
        let hd = dir.normalize_or(Vec3A::X);
        let th = (thumb - hd * hd.dot(thumb)).normalize_or(Vec3A::Y);
        self.b[h].matrix3 = hr * g.size;
        let wr = self.b[h].translation;
        let back = th.cross(hd);
        let grow = gutterglow_stage::body::along(line, g.long * g.size, g.size * 0.8);
        for (k, f) in ["f0", "f1", "f2", "f3", "th"].iter().enumerate() {
            let (a, b) = (self.i(&format!("{s}{f}a")), self.i(&format!("{s}{f}b")));
            let (ra, rb) = (self.m.rest(a), self.m.rest(b));
            let p = wr + hr * (ra - self.m.rest(h)) * g.size;
            let n = k as f32;
            let (f1, f2) = if k < 4 {
                let r = axis(back, (1.4 - n) * g.fan * side) * hr;
                let base = g.base * (0.8 + 0.25 * (n - 1.0).abs());
                (
                    axis(th, base * side) * r,
                    axis(th, (base + g.hook * (0.9 + 0.1 * n)) * side) * r,
                )
            } else {
                let r = axis(back, 34.0 * side) * hr;
                (r, axis(back, -30.0 * side) * r)
            };
            self.b[a] = Affine3A {
                matrix3: f1 * grow,
                translation: p,
            };
            self.b[b] = Affine3A {
                matrix3: f2 * grow,
                translation: p + f1 * grow * (rb - ra),
            };
        }
    }
    fn leg(
        &mut self,
        s: &str,
        ankle: Vec3A,
        bend: Vec3A,
        long: [f32; 2],
        thin: f32,
        toes: Vec3A,
        up: Vec3A,
    ) {
        let [t, k, f, o, e] = ["thigh", "shin", "foot", "toe", "toeend"].map(|n| format!("{s}{n}"));
        let hip = self.ride(&t, "pelvis");
        let la = (self.rest(&k) - self.rest(&t)).length();
        let lb = (self.rest(&f) - self.rest(&k)).length();
        let (kn, b, q) = Self::two(hip, ankle, la * long[0], lb * long[1], bend);
        self.bone(&t, &k, hip, kn - hip, Vec3A::X, b, long[0] * q, thin);
        self.bone(&k, &f, kn, ankle - kn, Vec3A::X, b, long[1] * q, thin);
        self.bone(&f, &o, ankle, toes, Vec3A::Y, up, 1.0, 1.0);
        let p = self.ride(&o, &f);
        self.bone(&o, &e, p, toes, Vec3A::Y, up, 1.0, 1.0);
        let p = self.ride(&e, &o);
        let (i, j) = (self.i(&e), self.i(&o));
        self.b[i] = Affine3A {
            matrix3: self.b[j].matrix3,
            translation: p,
        };
    }
    /// A chain of bones laid along a curve.
    fn lay(&mut self, chain: &str, p: &[Vec3A], fat: f32) {
        let Some(c) = self.m.chains.iter().position(|c| c.name == chain) else {
            return;
        };
        self.set[c] = true;
        let (first, n) = (self.m.chains[c].first, self.m.chains[c].count);
        for k in 0..n {
            let x = k as f32 / (n - 1) as f32 * (p.len() - 1) as f32;
            let i = (x as usize).min(p.len() - 2);
            let q = p[i].lerp(p[i + 1], x - i as f32);
            let d = p[(i + 2).min(p.len() - 1)] - p[i];
            let j = k.min(n - 2);
            let rest = self.m.rest(first + j + 1) - self.m.rest(first + j);
            let gap = {
                let y =
                    (k as f32 + 1.0).min(n as f32 - 1.0) / (n - 1) as f32 * (p.len() - 1) as f32;
                let i = (y as usize).min(p.len() - 2);
                p[i].lerp(p[i + 1], y - i as f32).distance(q)
            };
            // the pieces of a chain do not get longer than this; what grows over them fills the gaps
            let long = if k + 1 < n {
                (gap / rest.length()).min(1.5)
            } else {
                fat
            };
            self.b[first + k] = Affine3A {
                matrix3: frame(d, Vec3A::Z)
                    * frame(rest, Vec3A::Z).transpose()
                    * gutterglow_stage::body::along(rest.normalize(), long, fat),
                translation: q,
            };
        }
    }
    /// Cloth that nobody has moved goes along with what it hangs on.
    fn done(mut self, out: &mut [Affine3A], k: f32) {
        for (c, set) in self.m.chains.iter().zip(&self.set) {
            if *set {
                continue;
            }
            let p = self.m.bone(&c.parent);
            let clean = |a: &Affine3A| Affine3A {
                matrix3: Mat3A::from_cols(
                    a.matrix3.x_axis.normalize_or(Vec3A::X),
                    a.matrix3.y_axis.normalize_or(Vec3A::Y),
                    a.matrix3.z_axis.normalize_or(Vec3A::Z),
                ),
                translation: a.translation,
            };
            let go = clean(&self.b[p]) * clean(&self.old[p]).inverse();
            // it hangs, whatever the body does: only the place goes along
            let a = self.old[c.first].translation;
            let to = self.b[p].transform_point3a(self.m.rest(c.first) - self.m.rest(p));
            let go = if c.lift > 0.0 {
                Affine3A::from_translation((to - a).into())
            } else {
                go
            };
            for i in c.first..c.first + c.count {
                self.b[i] = go * self.old[i];
            }
        }
        for (o, n) in out.iter_mut().zip(&self.b) {
            *o = Affine3A {
                matrix3: o.matrix3 * (1.0 - k) + n.matrix3 * k,
                translation: o.translation.lerp(n.translation, k),
            };
        }
    }
}

// --- flesh ------------------------------------------------------------------------------------------------------------

/// What `grown.gdshader` makes of it.
pub mod stuff {
    /// black, engraved, with veins
    pub const LIMB: f32 = 1.0;
    pub const BONE: f32 = 2.0;
    pub const CLOTH: f32 = 3.0;
    pub const SKIN: f32 = 4.0;
    pub const EYE: f32 = 5.0;
}

/// Where a form puts what it grows. Places are in the fighter's own space.
pub struct Growth<'a> {
    pub flesh: &'a mut Tris,
    pub hot: &'a mut Tris,
    pub v: View,
    pub w: Affine3A,
    pub hue: Rgb,
    pub ghost: f32,
}
impl Growth<'_> {
    pub fn world(&self, p: Vec3A) -> Vec3 {
        let mut q: Vec3 = self.w.transform_point3a(p).into();
        // what is left behind comes down like a dropped coat
        q.y -= self.ghost * self.ghost * (0.5 + 0.12 * q.y);
        q
    }
    fn color(&self, k: f32, lit: f32) -> Color {
        let l = lit * (1.0 - self.ghost) * 0.5;
        Color::from_rgba(self.hue[0] * l, self.hue[1] * l, self.hue[2] * l, k / 8.0)
    }
    pub fn tube(&mut self, p: &[Vec3A], r: &dyn Fn(f32) -> f32, cross: usize, kind: f32, lit: f32) {
        let q: Vec<Vec3> = p.iter().map(|p| self.world(*p)).collect();
        let c = self.color(kind, lit);
        let g = (1.0 - self.ghost).powf(0.6);
        super::stage::tube(self.flesh, &q, &|u| (r(u) * g).max(0.0008), cross, c);
    }
    /// A strip of cloth along a curve, `side` across it; u runs to the torn end.
    pub fn strip(
        &mut self,
        p: &[Vec3A],
        side: &dyn Fn(f32) -> Vec3A,
        w: &dyn Fn(f32) -> f32,
        lit: f32,
    ) {
        let n = p.len();
        let c = self.color(stuff::CLOTH, lit);
        let first = self.flesh.v.len() as i32;
        let g = (1.0 - self.ghost).powf(0.5);
        for (i, q) in p.iter().enumerate() {
            let u = i as f32 / (n - 1) as f32;
            let s = side(u) * w(u) * g;
            let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3A::Y);
            let nn = d.cross(s).normalize_or(Vec3A::Z);
            for k in [-1.0f32, 0.0, 1.0] {
                let b = nn * (if k == 0.0 { 0.25 * s.length() } else { 0.0 });
                let at = self.world(*q + s * k + b);
                let no = self.w.matrix3 * (nn + s.normalize_or(Vec3A::X) * k * 0.7);
                self.flesh.vertex(
                    at,
                    no.normalize_or(Vec3A::Z).into(),
                    c,
                    (u * 0.998, 0.5 + 0.498 * k),
                );
            }
        }
        for i in 0..n as i32 - 1 {
            for k in 0..2 {
                let q = first + i * 3 + k;
                self.flesh.i.extend([q, q + 3, q + 1, q + 1, q + 3, q + 4]);
            }
        }
    }
    /// A line of light.
    pub fn thread(&mut self, p: &[Vec3A], w: &dyn Fn(f32) -> f32, a: f32) {
        let a = a * (1.0 - self.ghost * 1.6).max(0.0);
        if a < 0.01 {
            return;
        }
        let q: Vec<Vec3> = p.iter().map(|p| self.world(*p)).collect();
        let h = self.hue;
        strand(
            self.hot,
            &self.v,
            &q,
            w,
            &|u| Color::from_rgba(h[0], h[1], h[2], a * (1.0 - 0.6 * u)),
            0.0,
        );
    }
}

/// A curve through points.
pub fn curve(p: &[Vec3A], n: usize) -> Vec<Vec3A> {
    let q: Vec<Vec3> = p.iter().map(|p| (*p).into()).collect();
    super::stage::curve(&q, n)
        .into_iter()
        .map(Vec3A::from)
        .collect()
}

/// Jumps to another value now and then, -1..1, and is quiet between.
fn twitch(t: f32, seed: u32) -> f32 {
    jerk(t, 20.0, seed) * hash((t * 6.0) as u32 * 3 + seed)
}
fn v(x: f32, y: f32, z: f32) -> Vec3A {
    vec3a(x, y, z)
}
