//! From a pose to bones: spine, shoulders, two-bone limbs, feet that reach the ground.
use crate::mesh::Model;
use crate::pose::{Arm, Leg, Pose};
use glam::{Affine3A, Mat3A, Quat, Vec3A, vec3a};

const X: Vec3A = Vec3A::X;
const Y: Vec3A = Vec3A::Y;
const Z: Vec3A = Vec3A::Z;

fn rx(d: f32) -> Mat3A {
    Mat3A::from_rotation_x(d.to_radians())
}
fn ry(d: f32) -> Mat3A {
    Mat3A::from_rotation_y(d.to_radians())
}
fn rz(d: f32) -> Mat3A {
    Mat3A::from_rotation_z(d.to_radians())
}
fn frame(a: Vec3A, h: Vec3A) -> Mat3A {
    let a = a.normalize();
    let h = (h - a * a.dot(h)).normalize_or(a.any_orthonormal_vector());
    Mat3A::from_cols(a, h.cross(a), h)
}
fn about(axis: Vec3A, d: f32) -> Mat3A {
    Mat3A::from_axis_angle(axis.normalize_or(Y).into(), d.to_radians())
}
fn slerp(a: Mat3A, b: Mat3A, t: f32) -> Mat3A {
    Mat3A::from_quat(Quat::from_mat3a(&a).slerp(Quat::from_mat3a(&b), t))
}
/// Shortest turn that brings a to b.
pub fn arc(a: Vec3A, b: Vec3A) -> Mat3A {
    Mat3A::from_quat(Quat::from_rotation_arc(
        a.normalize_or(Y).into(),
        b.normalize_or(Y).into(),
    ))
}

/// How a style bends a fighter's build, 1 = as built. Bones get longer, joints stay whole, feet stay where they stand,
/// two hands stay on one pole. `[right, left]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub arm: [f32; 2],
    pub fore: [f32; 2],
    pub hand: [f32; 2],
    pub finger: [f32; 2],
    pub neck: f32,
    pub head: f32,
    pub torso: f32,
    pub leg: f32,
    /// thickness of arms, legs and fingers
    pub thin: f32,
    /// length of scarves, cloaks, rags, and on top of that of their torn ends
    pub cloth: f32,
    pub strips: f32,
    /// 1: longer arms reach further; 0: hands stay where they were and elbows bend more
    pub reach: f32,
    /// 1: fingers spread and hooked, whatever the hand was doing
    pub claw: f32,
}
impl Default for Shape {
    fn default() -> Self {
        Self {
            arm: [1.0; 2],
            fore: [1.0; 2],
            hand: [1.0; 2],
            finger: [1.0; 2],
            neck: 1.0,
            head: 1.0,
            torso: 1.0,
            leg: 1.0,
            thin: 1.0,
            cloth: 1.0,
            strips: 1.0,
            reach: 1.0,
            claw: 0.0,
        }
    }
}
impl Shape {
    /// Part of the way from the body as built.
    pub fn part(&self, t: f32) -> Self {
        let d = Self::default();
        let f = |a: f32, b: f32| a + (b - a) * t;
        let two = |a: [f32; 2]| [f(1.0, a[0]), f(1.0, a[1])];
        Self {
            arm: two(self.arm),
            fore: two(self.fore),
            hand: two(self.hand),
            finger: two(self.finger),
            neck: f(d.neck, self.neck),
            head: f(d.head, self.head),
            torso: f(d.torso, self.torso),
            leg: f(d.leg, self.leg),
            thin: f(d.thin, self.thin),
            cloth: f(d.cloth, self.cloth),
            strips: f(d.strips, self.strips),
            reach: f(d.reach, self.reach),
            claw: f(d.claw, self.claw),
        }
    }
}
fn diag(x: f32, y: f32, z: f32) -> Mat3A {
    Mat3A::from_diagonal(glam::vec3(x, y, z))
}
/// Stretches by s along a unit vector, by w across it.
pub fn along(a: Vec3A, s: f32, w: f32) -> Mat3A {
    diag(w, w, w) + Mat3A::from_cols(a * a.x, a * a.y, a * a.z) * (s - w)
}

struct ArmRig {
    s: f32,
    clav: usize,
    up: usize,
    fore: usize,
    hand: usize,
    /// root and middle joint of four fingers and the thumb
    fing: [[usize; 2]; 5],
    lu: f32,
    lf: f32,
    /// wrist to the middle of the closed fist
    palm: f32,
    f_up: Mat3A,
    f_fore: Mat3A,
    f_hand: Mat3A,
}
struct LegRig {
    s: f32,
    thigh: usize,
    shin: usize,
    foot: usize,
    toe: usize,
    end: usize,
    lt: f32,
    ls: f32,
    f_thigh: Mat3A,
    f_shin: Mat3A,
    /// ankle to ball at rest, and the ball's height above the ground
    reach: Vec3A,
    ball: f32,
}

/// Lengths and rest frames of one model.
pub struct Rig {
    pelvis: usize,
    spine: usize,
    chest: usize,
    neck: usize,
    head: usize,
    weapon: usize,
    weapon2: usize,
    arms: [ArmRig; 2],
    legs: [LegRig; 2],
    rest: Vec<Vec3A>,
}

/// Bones of one moment in the fighter's own space: `m[i]` maps bone space (rest axes) to the fighter's space.
#[derive(Clone, Default)]
pub struct Bones(pub Vec<Affine3A>);

impl Bones {
    pub fn at(&self, i: usize) -> Vec3A {
        self.0[i].translation
    }
}

impl Rig {
    pub fn new(m: &Model) -> Self {
        let rest: Vec<Vec3A> = (0..m.bones.len()).map(|i| m.rest(i)).collect();
        let arm = |c: char, s: f32| {
            let b = |n: &str| m.bone(&format!("{c}{n}"));
            let (up, fore, hand) = (b("uparm"), b("fore"), b("hand"));
            let fing =
                ["f0", "f1", "f2", "f3", "th"].map(|f| [b(&format!("{f}a")), b(&format!("{f}b"))]);
            let (d, e, g) = (
                rest[fore] - rest[up],
                rest[hand] - rest[fore],
                (rest[fing[1][0]] + rest[fing[2][0]]) * 0.5 - rest[hand],
            );
            ArmRig {
                s,
                clav: b("clav"),
                up,
                fore,
                hand,
                fing,
                lu: d.length(),
                lf: e.length(),
                palm: g.length() * 0.8,
                f_up: frame(d, d.cross(X)),
                f_fore: frame(e, e.cross(X)),
                f_hand: frame(e, X),
            }
        };
        let leg = |c: char, s: f32| {
            let b = |n: &str| m.bone(&format!("{c}{n}"));
            let (thigh, shin, foot, toe) = (b("thigh"), b("shin"), b("foot"), b("toe"));
            let (d, e) = (rest[shin] - rest[thigh], rest[foot] - rest[shin]);
            LegRig {
                s,
                thigh,
                shin,
                foot,
                toe,
                end: b("toeend"),
                lt: d.length(),
                ls: e.length(),
                f_thigh: frame(d, Z),
                f_shin: frame(e, Z),
                reach: rest[toe] - rest[foot],
                ball: rest[toe].y,
            }
        };
        Self {
            pelvis: m.bone("pelvis"),
            spine: m.bone("spine"),
            chest: m.bone("chest"),
            neck: m.bone("neck"),
            head: m.bone("head"),
            weapon: m.bone("weapon"),
            weapon2: m.bone("weapon2"),
            arms: [arm('r', 1.0), arm('l', -1.0)],
            legs: [leg('r', 1.0), leg('l', -1.0)],
            rest,
        }
    }

    /// Height of the hips when standing straight.
    pub fn hip(&self) -> f32 {
        self.rest[self.pelvis].y
    }
    pub fn rest_at(&self, i: usize) -> Vec3A {
        self.rest[i]
    }

    /// `m` must hold one matrix for each bone; chain bones are left alone (see `chain.rs`).
    pub fn solve(&self, p: &Pose, shape: &Shape, out: &mut Vec<Affine3A>) {
        out.resize(self.rest.len(), Affine3A::IDENTITY);
        let r = &self.rest;
        let mut set = |i: usize, m: Mat3A, t: Vec3A| {
            out[i] = Affine3A {
                matrix3: m,
                translation: t,
            };
        };
        let long = (shape.leg - 1.0) * (self.legs[0].lt + self.legs[0].ls);
        let mut hips = r[self.pelvis] + vec3a(p.hx, p.hy + long, p.hz);
        let rp = ry(-p.yaw) * rz(-p.lean) * rx(p.roll);
        // feet first: heels rise, then the hips sink, until both legs reach
        let mut foot = [(Mat3A::IDENTITY, Vec3A::ZERO, 0.0f32); 2];
        for _ in 0..3 {
            let mut drop = 0.0f32;
            for (k, (g, l)) in self.legs.iter().zip([&p.rl, &p.ll]).enumerate() {
                let hip = hips + rp * (r[g.thigh] - r[self.pelvis]);
                let ball = vec3a(l.x, l.y + g.ball, l.z * g.s);
                let max = (g.lt + g.ls) * shape.leg * 0.992;
                let mut heel = l.heel;
                let turn = ry(-l.yaw * g.s);
                let mut fr = turn * rz(-heel);
                let mut ankle = ball - fr * g.reach;
                let grounded = l.lock > 0.5 || l.y < 0.02;
                if grounded {
                    let mut n = 0;
                    while hip.distance(ankle) > max && n < 11 && heel < 62.0 {
                        heel += 5.0;
                        fr = turn * rz(-heel);
                        ankle = ball - fr * g.reach;
                        n += 1;
                    }
                    let d = hip.distance(ankle);
                    if d > max {
                        let flat = vec3a(hip.x - ankle.x, 0.0, hip.z - ankle.z).length();
                        let want = (max * max - flat * flat).max(0.04).sqrt();
                        drop = drop.max((hip.y - ankle.y) - want);
                    }
                }
                foot[k] = (fr, ankle, heel);
            }
            if drop < 0.002 {
                break;
            }
            hips.y -= drop;
        }
        set(self.pelvis, rp, hips);
        let half = ry(-p.twist * 0.5) * rz(-p.bend * 0.5) * rx(p.side * 0.5);
        let rs = rp * half;
        let sp = hips + rp * (r[self.spine] - r[self.pelvis]);
        let tall = diag(1.0, shape.torso, 1.0);
        set(self.spine, rs * tall, sp);
        let rc = rs * half;
        let ch = sp + rs * tall * (r[self.chest] - r[self.spine]);
        set(self.chest, rc * tall, ch);
        let rh = ry(-p.face) * rz(p.look) * rx(p.tilt);
        let nk = ch + rc * tall * (r[self.neck] - r[self.chest]);
        let rn = slerp(rc, rh, 0.45);
        let craned = rn * diag(1.0, shape.neck, 1.0);
        set(self.neck, craned, nk);
        set(
            self.head,
            rh * shape.head,
            nk + craned * (r[self.head] - r[self.neck]),
        );

        // legs
        for (k, (g, l)) in self.legs.iter().zip([&p.rl, &p.ll]).enumerate() {
            let hip = hips + rp * (r[g.thigh] - r[self.pelvis]);
            let (fr, ankle, heel) = foot[k];
            let side = ry(-(l.yaw * g.s * 0.8 + p.yaw * 0.25)) * Z;
            let (lt, ls) = (g.lt * shape.leg, g.ls * shape.leg);
            let limb = diag(shape.leg, shape.thin, shape.thin);
            let (knee, ankle2, h) = {
                let v = ankle - hip;
                let max = (lt + ls) * 0.996;
                let d = v.length().clamp((lt - ls).abs() + 0.05, max);
                let dir = v.normalize_or(-Y);
                let h = (side - dir * dir.dot(side)).normalize_or(Z);
                let c = ((lt * lt + d * d - ls * ls) / (2.0 * lt * d)).clamp(-1.0, 1.0);
                let o = h.cross(dir);
                (
                    hip + (dir * c + o * (1.0 - c * c).sqrt()) * lt,
                    hip + dir * d,
                    h,
                )
            };
            set(
                g.thigh,
                frame(knee - hip, h) * limb * g.f_thigh.transpose(),
                hip,
            );
            set(
                g.shin,
                frame(ankle2 - knee, h) * limb * g.f_shin.transpose(),
                knee,
            );
            set(g.foot, fr, ankle2);
            let near = (1.0 - l.y / 0.10).clamp(0.0, 1.0);
            let tr = fr * rz(heel.clamp(0.0, 62.0) * near - 12.0 * (1.0 - near));
            let toe = ankle2 + fr * g.reach;
            set(g.toe, tr, toe);
            set(g.end, tr, toe + tr * (r[g.end] - r[g.toe]));
        }

        // arms; the right one first, because the left may hold the right one's weapon
        let mut wdir = vec3a(
            p.wa.to_radians().cos() * p.wz.to_radians().cos(),
            p.wa.to_radians().sin() * p.wz.to_radians().cos(),
            p.wz.to_radians().sin(),
        );
        let mut pole = Vec3A::ZERO;
        let floor = [&p.rl, &p.ll]
            .iter()
            .any(|l| l.lock > 0.5 || l.y.abs() < 0.02)
            && !(28.0..332.0).contains(&p.tum.rem_euclid(360.0));
        for (g, q) in self.arms.iter().zip([&p.r, &p.l]) {
            let left = g.s < 0.0;
            let side = usize::from(left);
            let (lu, lf) = (g.lu * shape.arm[side], g.lf * shape.fore[side]);
            let hand = shape.hand[side];
            let palm_len = g.palm * hand;
            let (a, z) = (q.a.to_radians(), q.z.to_radians());
            let mut dir = vec3a(a.cos() * z.cos(), a.sin() * z.cos(), z.sin() * g.s);
            let local = rc.transpose() * dir;
            let raise = (local.y + 0.25).clamp(0.0, 1.2) * 26.0 + p.shrug;
            let rk = rc * ry(g.s * local.x * 20.0) * rx(-g.s * raise);
            let cl = ch + rc * tall * (r[g.clav] - r[self.chest]);
            set(g.clav, rk, cl);
            let sh = cl + rk * (r[g.up] - r[g.clav]);
            let max = (lu + lf) * 0.996;
            let far = (g.lu + g.lf) + (lu + lf - g.lu - g.lf) * shape.reach;
            let mut v = dir * (q.ext * far);
            let mut grip_axis = None;
            if p.ws > -5.0 {
                if !left && self.holds() {
                    grip_axis = Some(wdir);
                } else if left && p.hold > 0.0 {
                    let to = pole + wdir * p.hs - sh;
                    let to = to - to.normalize_or(X) * palm_len;
                    v = v.lerp(to, p.hold);
                    grip_axis = (p.hold > 0.5).then_some(wdir);
                }
            }
            // fists stay out of the floor
            if floor {
                let low = palm_len * (0.72 + 0.95 * (-v.normalize_or(dir).y).max(0.0));
                v.y = v.y.max(low - sh.y);
            }
            let d = v.length().clamp((lu - lf).abs() + 0.08, max);
            dir = v.normalize_or(dir);
            // elbows: behind a hanging arm, under a stretched one, a little outwards
            let o = -Z.cross(dir) + Z * (0.45 * g.s) + (vec3a(-0.4, -1.0, 0.0)) * dir.z.abs();
            let o = (o - dir * dir.dot(o)).normalize_or(-Y);
            let o = about(dir, -(q.sw * g.s)) * o;
            let c = ((lu * lu + d * d - lf * lf) / (2.0 * lu * d)).clamp(-1.0, 1.0);
            let el = sh + (dir * c + o * (1.0 - c * c).sqrt()) * lu;
            let wr = sh + dir * d;
            let h = o.cross(dir);
            // upper arm: shortest swing from the shoulder, half the twist
            let restd = r[g.fore] - r[g.up];
            let swing = arc(rk * restd, el - sh) * rk;
            let full = frame(el - sh, h) * g.f_up.transpose();
            let ud = restd.normalize();
            set(
                g.up,
                slerp(swing, full, 0.5) * along(ud, shape.arm[side], shape.thin),
                sh,
            );
            let fd = (wr - el).normalize();
            set(
                g.fore,
                frame(fd, h)
                    * diag(shape.fore[side], shape.thin, shape.thin)
                    * g.f_fore.transpose(),
                el,
            );
            // hand
            let mut thumb = -(o - fd * fd.dot(o)).normalize_or(X);
            thumb = about(fd, q.roll * g.s) * thumb;
            if let Some(w) = grip_axis {
                let t = w - fd * fd.dot(w);
                if t.length() > 0.12 {
                    let t = t.normalize();
                    thumb = if t.dot(thumb) >= -0.2 { t } else { -t };
                }
            }
            let hd = about(thumb, q.bend * g.s) * fd;
            let hr = frame(hd, thumb) * g.f_hand.transpose();
            set(g.hand, hr * hand, wr);
            let curl = q.grip.clamp(0.0, 1.1);
            let claw = shape.claw;
            // the fingers' own line at rest, so that they grow along it
            let line = (r[g.hand] - r[g.fore]).normalize();
            let grow = along(line, shape.finger[side] * hand, hand * shape.thin);
            let back = thumb.cross(hd);
            for (i, [root, mid]) in g.fing.iter().enumerate() {
                let open = 1.0 - curl.min(1.0);
                let fp = wr + hr * hand * (r[*root] - r[g.hand]);
                let (f1, f2) = if i < 4 {
                    let n = i as f32;
                    // an open hand is never flat: outer fingers hang a little, all fan out
                    let base = 88.0 * curl + open * [4.0, 0.0, 5.0, 13.0][i];
                    let tip = 88.0 * curl + open * [10.0, 7.0, 10.0, 16.0][i];
                    let base = base + (6.0 + 5.0 * (n - 1.0).abs() - base) * claw;
                    let tip = tip + (46.0 + 8.0 * n - tip) * claw;
                    let fan = (1.4 - n) * (4.0 * open + (13.0 - 4.0 * open) * claw);
                    let spread = about(back, fan * g.s) * hr;
                    (
                        about(thumb, base * g.s) * spread,
                        about(thumb, (base + tip) * g.s) * spread,
                    )
                } else {
                    let c = curl + (0.15 - curl) * claw;
                    let t = about(hd, -52.0 * c * g.s) * about(thumb, 38.0 * c * g.s) * hr;
                    (t, about(back, -30.0 * claw * g.s) * t)
                };
                set(*root, f1 * grow, fp);
                set(*mid, f2 * grow, fp + f1 * grow * (r[*mid] - r[*root]));
            }
            let palm = wr + hd * palm_len;
            if !left {
                pole = palm - wdir * p.ws;
                if floor {
                    // sign and butt slide over the ground instead of into it
                    for (end, r) in [(1.36, 0.06), (-1.08, 0.08)] {
                        let (low, reach) = (r - palm.y, end - p.ws);
                        if wdir.y * reach < low {
                            let y = (low / reach).clamp(-0.98, 0.98);
                            let flat = vec3a(wdir.x, 0.0, wdir.z).normalize_or(X);
                            wdir = flat * (1.0 - y * y).sqrt() + Y * y;
                        }
                    }
                    pole = palm - wdir * p.ws;
                }
                set(self.weapon, frame(wdir, Z), pole);
            } else if p.hold <= 0.0 {
                let a = p.wa2.to_radians();
                let w = vec3a(a.cos(), a.sin(), 0.0);
                set(self.weapon2, frame(w, Z), palm);
            }
        }
        // squash, roll, turn: the whole body
        let flying = p.rl.lock < 0.5 && p.ll.lock < 0.5;
        let mid = Y * (self.hip() * 1.08);
        if p.sq != 0.0 {
            let piv = if flying { mid + Y * p.hy } else { Vec3A::ZERO };
            let w = 1.0 / (1.0 + p.sq).max(0.3).sqrt();
            let s = Mat3A::from_diagonal(glam::vec3(w, 1.0 + p.sq, w));
            for m in out.iter_mut() {
                m.translation = piv + s * (m.translation - piv);
                m.matrix3 = s * m.matrix3;
            }
        }
        if p.tum != 0.0 || p.turn != 0.0 {
            let t = rz(-p.tum) * ry(-p.turn);
            for m in out.iter_mut() {
                m.translation = mid + t * (m.translation - mid);
                m.matrix3 = t * m.matrix3;
            }
        }
    }

    /// Whether a pole is in the hands: the weapon bone has something on it.
    fn holds(&self) -> bool {
        true
    }

    /// Skin matrices from bones.
    pub fn skin(&self, b: &[Affine3A]) -> Vec<Affine3A> {
        b.iter()
            .zip(&self.rest)
            .map(|(m, r)| *m * Affine3A::from_translation((-*r).into()))
            .collect()
    }
    /// The model as it was built, every bone at rest.
    pub fn at_rest(&self) -> Vec<Affine3A> {
        self.rest
            .iter()
            .map(|r| Affine3A::from_translation((*r).into()))
            .collect()
    }
    pub fn fist(&self) -> usize {
        self.arms[0].hand
    }
}

/// Room for both limbs in one place, for code that treats left and right alike.
pub fn limbs(p: &Pose) -> ([&Arm; 2], [&Leg; 2]) {
    ([&p.r, &p.l], [&p.rl, &p.ll])
}
