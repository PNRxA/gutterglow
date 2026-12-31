//! One fighter's part: keys, where its feet go, which way it looks. All times are action time (hit stop and slow
//! motion are laid over it by `fight.rs`).
use crate::ease::{Ease, lerp, smooth};
use crate::pose::{Leg, Pose};
use glam::{Vec3, vec3};

pub type Cycle = fn(f32, f32) -> Pose;

#[derive(Clone, Copy)]
pub enum Src {
    Pose(Pose),
    /// a run that goes by the way covered; the number is metres a cycle
    Cycle(Cycle, f32),
}
#[derive(Clone, Copy)]
pub struct Key {
    pub t: f32,
    pub src: Src,
    pub ease: Ease,
}

/// How the fighter's origin (between the feet) moves.
#[derive(Clone, Copy, Debug)]
pub enum Go {
    Stay,
    /// to x (and y) by a time
    To(f32, f32, Ease),
    /// thrown: velocity, gravity, drag
    Arc {
        v: Vec3,
        g: f32,
        drag: f32,
    },
    /// from standing to a speed along x, metres a second, within some seconds
    Dash(f32, f32),
    /// in the other one's fist
    Held,
}
#[derive(Clone, Copy)]
struct Seg {
    t: f32,
    p: Vec3,
    go: Go,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Cut {
    /// the weapon's outer part, swung
    Swing,
    /// straight ahead: across the weapon
    Thrust,
}

#[derive(Default)]
pub struct Track {
    keys: Vec<Key>,
    segs: Vec<Seg>,
    /// time, direction afterwards, half the time it takes
    faces: Vec<(f32, f32, f32)>,
    pub cuts: Vec<(f32, f32, Cut)>,
    /// see `Pose::sized`
    size: f32,
    wrap: f32,
    roll: f32,
    feet: Vec<[Option<Vec3>; 2]>,
    /// way covered, in steps of 1/120 s
    way: Vec<f32>,
}

/// What a track says at one moment.
#[derive(Clone, Copy)]
pub struct Now {
    pub pose: Pose,
    pub root: Vec3,
    pub facing: f32,
    pub held: bool,
    /// feet standing still in the world
    pub planted: [bool; 2],
}

impl Track {
    pub fn new(x: f32, facing: f32, size: f32) -> Self {
        Self {
            size,
            segs: vec![Seg {
                t: -10.0,
                p: vec3(x, 0.0, 0.0),
                go: Go::Stay,
            }],
            faces: vec![(-10.0, facing, 0.01)],
            ..Self::default()
        }
    }
    pub fn key(&mut self, t: f32, p: Pose, ease: Ease) -> &mut Self {
        let mut p = p.sized(self.size);
        p.wa += self.wrap;
        p.tum += self.roll;
        if let Some(k) = self.keys.last() {
            assert!(t > k.t, "key at {t} after one at {}", k.t);
        }
        self.keys.push(Key {
            t,
            src: Src::Pose(p),
            ease,
        });
        self
    }
    pub fn cycle(&mut self, t: f32, c: Cycle, stride: f32, ease: Ease) -> &mut Self {
        self.keys.push(Key {
            t,
            src: Src::Cycle(c, stride * self.size),
            ease,
        });
        self
    }
    /// Keeps drifting the way the last key came, by a share of it: nobody ever freezes.
    pub fn drift(&mut self, t: f32, k: f32) -> &mut Self {
        if let [.., a, b] = self.keys.as_slice()
            && let Src::Pose(q) = b.src
        {
            let from = match a.src {
                Src::Pose(p) => p,
                Src::Cycle(..) => q,
            };
            let mut n = from.mix(&q, 1.0 + k);
            // feet, spins and grips stay
            (n.rl, n.ll, n.eye, n.hold, n.tum) = (q.rl, q.ll, q.eye, q.hold, q.tum);
            (n.ws, n.hs, n.alive, n.sq) = (q.ws, q.hs, q.alive, q.sq * 0.4);
            n.wa = q.wa + (n.wa - q.wa).clamp(-6.0, 6.0);
            n.r.a = q.r.a + (n.r.a - q.r.a).clamp(-7.0, 7.0);
            n.l.a = q.l.a + (n.l.a - q.l.a).clamp(-7.0, 7.0);
            n.r.ext = n.r.ext.min(1.0);
            n.l.ext = n.l.ext.min(1.0);
            self.keys.push(Key {
                t,
                src: Src::Pose(n),
                ease: Ease::Out,
            });
        }
        self
    }
    /// The pole has turned round: later keys count from here (degrees, whole turns).
    pub fn wound(&mut self, d: f32) -> &mut Self {
        self.wrap += d;
        self
    }
    /// The same for the body after a somersault.
    pub fn rolled(&mut self, d: f32) -> &mut Self {
        self.roll += d;
        self
    }
    pub fn go(&mut self, t: f32, go: Go) -> &mut Self {
        let mut p = self.root(t);
        if p.y.abs() < 0.12 {
            p.y = 0.0; // came down between two samples
        }
        self.segs.push(Seg { t, p, go });
        self
    }
    /// Starts the next way somewhere else (after having been held).
    pub fn from(&mut self, t: f32, p: Vec3, go: Go) -> &mut Self {
        self.segs.push(Seg { t, p, go });
        self
    }
    pub fn face(&mut self, t: f32, facing: f32, half: f32) -> &mut Self {
        self.faces.push((t, facing, half));
        self
    }
    pub fn cut(&mut self, t0: f32, t1: f32, c: Cut) -> &mut Self {
        self.cuts.push((t0, t1, c));
        self
    }

    pub fn root(&self, t: f32) -> Vec3 {
        let Some(i) = self.segs.iter().rposition(|s| s.t <= t) else {
            return self.segs[0].p;
        };
        let s = &self.segs[i];
        let d = t - s.t;
        match s.go {
            Go::Stay | Go::Held => s.p,
            Go::To(x, by, e) => {
                let k = e.at(d / (by - s.t));
                vec3(lerp(s.p.x, x, k), s.p.y, s.p.z)
            }
            Go::Dash(v, up) => {
                let way = if d < up {
                    d * d / (2.0 * up)
                } else {
                    d - up * 0.5
                };
                s.p + vec3(v * way, 0.0, 0.0)
            }
            Go::Arc { v, g, drag } => {
                if drag < 1e-3 {
                    s.p + v * d - vec3(0.0, 0.5 * g * d * d, 0.0)
                } else {
                    let e = (1.0 - (-drag * d).exp()) / drag;
                    s.p + vec3(v.x * e, (v.y + g / drag) * e - g * d / drag, v.z * e)
                }
            }
        }
    }
    /// When an arc that starts at `t` comes down to height y.
    pub fn lands(&self, t: f32, y: f32) -> f32 {
        let mut q = t + 0.03;
        while (self.root(q).y > y || self.root(q + 0.002).y > self.root(q).y) && q < t + 6.0 {
            q += 0.002;
        }
        q
    }
    fn held(&self, t: f32) -> bool {
        self.segs
            .iter()
            .rev()
            .find(|s| s.t <= t)
            .is_some_and(|s| matches!(s.go, Go::Held))
    }
    pub fn facing(&self, t: f32) -> f32 {
        self.faces
            .iter()
            .rev()
            .find(|f| f.0 <= t)
            .map_or(1.0, |f| f.1)
    }
    fn turn(&self, t: f32) -> f32 {
        let mut a: f32 = 0.0;
        for (q, _, h) in &self.faces[1..] {
            a = a.max(86.0 * smooth(0.0, 1.0, 1.0 - (t - q).abs() / h));
        }
        a
    }

    /// Call when all keys are in: works out where feet stand and how far runs have gone.
    pub fn finish(&mut self, end: f32) {
        let n = (end * 120.0) as usize + 2;
        self.way = Vec::with_capacity(n);
        let mut w = 0.0;
        for i in 0..n {
            let t = i as f32 / 120.0;
            self.way.push(w);
            w += (self.root(t + 1.0 / 120.0).x - self.root(t).x).abs();
        }
        self.feet.clear();
        for i in 0..self.keys.len() {
            let mut f = [None; 2];
            if let Src::Pose(p) = self.keys[i].src {
                for (k, l) in [p.rl, p.ll].into_iter().enumerate() {
                    if l.lock > 0.5 {
                        let t = self.keys[i].t;
                        let s = if k == 0 { 1.0 } else { -1.0 };
                        let own = self.root(t) + vec3(self.facing(t) * l.x, 0.0, l.z * s);
                        let old = i.checked_sub(1).and_then(|j| self.feet[j][k]);
                        f[k] = Some(match old {
                            Some(o) if own.distance(o) < 0.13 => o,
                            _ => own,
                        });
                    }
                }
            }
            self.feet.push(f);
        }
    }

    fn value(&self, i: usize, t: f32) -> Pose {
        match self.keys[i].src {
            Src::Pose(p) => p,
            Src::Cycle(c, stride) => {
                let x = (t * 120.0).max(0.0);
                let j = (x as usize).min(self.way.len() - 2);
                let w = lerp(self.way[j], self.way[j + 1], (x - j as f32).min(1.0));
                let v = (self.way[j + 1] - self.way[j]) * 120.0;
                let mut p =
                    c((w / stride).rem_euclid(1.0), (v / 7.0).clamp(0.6, 1.1)).sized(self.size);
                p.wa += 360.0 * (self.wrap_at(i) / 360.0).round();
                p.tum = self.tum_at(i);
                p
            }
        }
    }
    /// Whole turns of the pole at a cycle, from the key before it.
    fn wrap_at(&self, i: usize) -> f32 {
        for k in self.keys[..i].iter().rev() {
            if let Src::Pose(p) = k.src {
                return p.wa - 194.0;
            }
        }
        0.0
    }

    fn tum_at(&self, i: usize) -> f32 {
        for k in self.keys[..i].iter().rev() {
            if let Src::Pose(p) = k.src {
                return 360.0 * (p.tum / 360.0).round();
            }
        }
        0.0
    }

    pub fn at(&self, t: f32) -> Now {
        let root = self.root(t);
        let facing = self.facing(t);
        let turn = self.turn(t);
        let local = |w: Vec3, l: Leg, side: f32| -> Leg {
            let d = w - root;
            let d = glam::Quat::from_rotation_y(turn.to_radians()) * vec3(d.x * facing, d.y, d.z);
            Leg {
                x: d.x,
                y: d.y + l.y,
                z: d.z * side,
                ..l
            }
        };
        let i = self.keys.iter().rposition(|k| k.t <= t).unwrap_or(0);
        let mut planted = [false; 2];
        let mut p;
        if i + 1 >= self.keys.len() || t < self.keys[0].t {
            p = self.value(i, t);
            for k in 0..2 {
                if let Some(w) = self.feet[i][k] {
                    planted[k] = true;
                    let l = if k == 0 { &mut p.rl } else { &mut p.ll };
                    *l = local(w, *l, if k == 0 { 1.0 } else { -1.0 });
                }
            }
        } else {
            let (a, b) = (&self.keys[i], &self.keys[i + 1]);
            let x = (t - a.t) / (b.t - a.t);
            let (va, vb) = (self.value(i, t), self.value(i + 1, t));
            let e = b.ease.at(x);
            if b.ease == Ease::Thru || a.ease == Ease::Thru {
                let i0 = i.saturating_sub(1);
                let i3 = (i + 2).min(self.keys.len() - 1);
                // stops at ends that are not passed through
                let q0 = if a.ease == Ease::Thru {
                    (self.value(i0, t), self.keys[i0].t)
                } else {
                    (va, a.t - 0.1)
                };
                let q3 = if b.ease == Ease::Thru {
                    (self.value(i3, t), self.keys[i3].t)
                } else {
                    (vb, b.t + 0.1)
                };
                p = Pose::curve([&q0.0, &va, &vb, &q3.0], [q0.1, a.t, b.t, q3.1], t);
            } else {
                p = va.mix(&vb, e);
            }
            for k in 0..2 {
                let side = if k == 0 { 1.0 } else { -1.0 };
                let leg = |q: &Pose| if k == 0 { q.rl } else { q.ll };
                let (la, lb) = (leg(&va), leg(&vb));
                let mixed = |a: Leg, b: Leg, e: f32| {
                    let m = |x: f32, y: f32| lerp(x, y, e);
                    Leg {
                        x: m(a.x, b.x),
                        y: m(a.y, b.y),
                        z: m(a.z, b.z),
                        heel: m(a.heel, b.heel),
                        yaw: m(a.yaw, b.yaw),
                        lock: m(a.lock, b.lock),
                    }
                };
                let near = |w: Vec3, l: Leg| {
                    let q = local(w, l, side);
                    // lets go bit by bit when the body is too far away
                    let far = smooth(0.45, 1.0, (q.x - l.x).hypot(q.y - l.y));
                    Leg {
                        x: lerp(q.x, l.x, far),
                        y: lerp(q.y, l.y, far),
                        z: lerp(q.z, l.z, far),
                        ..q
                    }
                };
                let l = match (self.feet[i][k], self.feet[i + 1][k]) {
                    (Some(wa), Some(wb)) => {
                        let d = wa.distance(wb);
                        if d < 0.02 {
                            planted[k] = true;
                            mixed(local(wa, la, side), local(wa, lb, side), e)
                        } else {
                            // a step, a little ahead of the body
                            let s = smooth(0.0, 0.85, e.max(x * 0.6));
                            let w = wa.lerp(wb, s);
                            let mut l = mixed(local(w, la, side), local(w, lb, side), e);
                            l.y += (0.26 * d).min(0.17) * (s * std::f32::consts::PI).sin();
                            planted[k] = s > 0.999;
                            l.lock = if planted[k] { 1.0 } else { 0.8 };
                            l
                        }
                    }
                    (Some(_), None) | (None, Some(_)) => {
                        let a = self.feet[i][k].map_or(la, |w| near(w, la));
                        let b = self.feet[i + 1][k].map_or(lb, |w| near(w, lb));
                        let mut l = mixed(a, b, e);
                        // from standing to running and back: the foot is lifted, not dragged
                        let d = (a.x - b.x).abs();
                        if la.lock > 0.5 && lb.lock > 0.5 && d > 0.08 {
                            l.y += (0.3 * d).min(0.16) * (e * std::f32::consts::PI).sin();
                            l.lock = 0.8;
                        }
                        l
                    }
                    (None, None) => {
                        let l = leg(&p);
                        planted[k] = l.lock > 0.9;
                        l
                    }
                };
                if k == 0 {
                    p.rl = l;
                } else {
                    p.ll = l;
                }
            }
        }
        p.turn += turn;
        p.r.ext = p.r.ext.clamp(0.3, 1.0);
        p.l.ext = p.l.ext.clamp(0.3, 1.0);
        let p = p.breathe(t, 0.55);
        Now {
            pose: p,
            root,
            facing,
            held: self.held(t),
            planted,
        }
    }
}
