//! The tube drawing of a fighter (`tools/signs`): read, bent to a pose, looked at from the camera.
use godot::classes::FileAccess;
use gutterglow_stage::show::{Body, Cast};
use gutterglow_stage::{Mat3A, Vec3, Vec3A};

const DIRS: usize = 24;

struct Limb {
    seg: [usize; 2],
    f: f32,
    /// the segment next door and its share
    near: [usize; 2],
    w: f32,
    phi: f32,
    lift: f32,
    hug: bool,
    e: [Vec3A; 4],
    r: [f32; DIRS],
}

enum Point {
    Limb(Box<Limb>),
    Rest {
        bone: usize,
        flip: bool,
        p: Vec3A,
    },
    Chain {
        a: usize,
        b: usize,
        f: f32,
        p: Vec3A,
    },
}

pub struct Line {
    /// 0 or 1: which of the fighter's two gases
    pub gas: usize,
    pub closed: bool,
    curve: bool,
    pub r: f32,
    /// the last flicker of an empty sign: always on
    pub remnant: bool,
    pub weapon: bool,
    /// share of light at which it comes on
    pub order: f32,
    points: Vec<Point>,
}

pub struct Sign {
    pub lines: Vec<Line>,
}

/// Every line bent as the body is, in the world.
pub type Drawing = Vec<Vec<Vec3>>;

/// A curve through all points (centripetal), `n` steps between two.
pub fn curve(q: &[Vec3], n: usize) -> Vec<Vec3> {
    let l = q.len();
    if l < 3 {
        return q.to_vec();
    }
    let at = |i: isize| -> Vec3 {
        if i < 0 {
            q[0] * 2.0 - q[1]
        } else if i as usize >= l {
            q[l - 1] * 2.0 - q[l - 2]
        } else {
            q[i as usize]
        }
    };
    let mut out = Vec::with_capacity((l - 1) * n + 1);
    for i in 0..l - 1 {
        let p = [-1, 0, 1, 2].map(|k| at(i as isize + k));
        let mut t = [0.0f32; 4];
        for k in 1..4 {
            t[k] = t[k - 1] + p[k].distance(p[k - 1]).sqrt().max(1e-3);
        }
        for s in 0..n {
            let x = t[1] + (t[2] - t[1]) * s as f32 / n as f32;
            let m = |a: Vec3, b: Vec3, u: f32, v: f32| a + (b - a) * ((x - u) / (v - u));
            let (a, b, c) = (
                m(p[0], p[1], t[0], t[1]),
                m(p[1], p[2], t[1], t[2]),
                m(p[2], p[3], t[2], t[3]),
            );
            let (d, e) = (m(a, b, t[0], t[2]), m(b, c, t[1], t[3]));
            out.push(m(d, e, t[1], t[2]));
        }
    }
    out.push(q[l - 1]);
    out
}

/// Straight pieces with bent corners, as glass is bent over a flame. Closed ones keep a gap for the electrodes.
pub fn bent(q: &[Vec3], closed: bool, r: f32) -> Vec<Vec3> {
    let mut p = q.to_vec();
    if closed {
        let (a, b) = (p[p.len() - 1], p[0]);
        let m = a.lerp(b, 0.5);
        let g = (b - a).normalize_or_zero() * 0.02;
        p.insert(0, m + g);
        p.push(m - g);
    }
    let l = p.len();
    let mut out = vec![p[0]];
    for i in 1..l {
        let (a, b) = (p[i - 1], p[i]);
        let len = a.distance(b);
        let cut = (r / len.max(1e-4)).min(0.45);
        for k in 1..4 {
            let f = k as f32 / 4.0;
            let (u, v) = (
                if i == 1 { 0.0 } else { cut },
                if i == l - 1 { 1.0 } else { 1.0 - cut },
            );
            out.push(a.lerp(b, u + (v - u) * f));
        }
        if i == l - 1 {
            out.push(b);
        } else {
            let c = p[i + 1];
            let cut2 = (r / b.distance(c).max(1e-4)).min(0.45);
            let (s, e) = (b.lerp(a, cut), b.lerp(c, cut2));
            for k in 0..=4 {
                let f = k as f32 / 4.0;
                out.push(s.lerp(b, f).lerp(b.lerp(e, f), f));
            }
        }
    }
    out
}

pub fn length(p: &[Vec3]) -> f32 {
    p.windows(2).map(|w| w[0].distance(w[1])).sum()
}

impl Sign {
    pub fn load(name: &str) -> Self {
        let path = format!("res://assets/signs/{name}.sign");
        let text = FileAccess::get_file_as_string(&path).to_string();
        assert!(!text.is_empty(), "no sign {path}");
        Self::parse(&text)
    }

    fn parse(text: &str) -> Self {
        let mut lines: Vec<Line> = vec![];
        for row in text.lines() {
            let w: Vec<&str> = row.split_whitespace().collect();
            if w[0] == "line" {
                let n: Vec<f32> = w[4..].iter().map(|x| num(x)).collect();
                lines.push(Line {
                    gas: if w[2] == "2" { 1 } else { 0 },
                    curve: w[3] == "c",
                    closed: n[0] > 0.5,
                    r: n[1],
                    remnant: n[2] > 0.5,
                    weapon: n[3] > 0.5,
                    order: 0.0,
                    points: vec![],
                });
                continue;
            }
            let v: Vec<f32> = w[1..].iter().map(|x| num(x)).collect();
            let i = |k: usize| v[k] as usize;
            let p3 = |k: usize| Vec3A::new(v[k], v[k + 1], v[k + 2]);
            let p = match w[0] {
                "L" => {
                    let mut r = [0.0; DIRS];
                    r.copy_from_slice(&v[21..21 + DIRS]);
                    Point::Limb(Box::new(Limb {
                        seg: [i(0), i(1)],
                        f: v[2],
                        near: [i(3), i(4)],
                        w: v[5],
                        phi: v[6],
                        lift: v[7],
                        hug: v[8] > 0.5,
                        e: [p3(9), p3(12), p3(15), p3(18)],
                        r,
                    }))
                }
                "R" => Point::Rest {
                    bone: i(0),
                    flip: v[1] > 0.5,
                    p: p3(2),
                },
                _ => Point::Chain {
                    a: i(0),
                    b: i(1),
                    f: v[2],
                    p: p3(3),
                },
            };
            if let Some(l) = lines.last_mut() {
                l.points.push(p);
            }
        }
        let n = lines.iter().filter(|l| !l.remnant).count() as f32;
        let mut k = 0.0;
        for l in &mut lines {
            if !l.remnant {
                l.order = (k + 0.5) / n;
                k += 1.0;
            }
        }
        Self { lines }
    }

    /// The lines on a posed body, seen from `eye`.
    pub fn draw(&self, cast: &Cast, b: &Body, eye: Vec3) -> Drawing {
        let skin = cast.rigs[b.who].skin(&b.bones);
        let own = b.world.inverse();
        let look = (own.transform_point3a(eye.into()) - Vec3A::new(0.0, 1.1, 0.0)).normalize();
        let joint = |i: usize| b.bones[i].translation;
        self.lines
            .iter()
            .map(|l| {
                let q: Vec<Vec3> = l
                    .points
                    .iter()
                    .map(|p| {
                        let p = match p {
                            Point::Rest { bone, flip, p } => {
                                let m = &skin[*bone];
                                let mut p = *p;
                                if *flip && (m.matrix3 * Vec3A::Z).dot(look) < 0.0 {
                                    p.z = -p.z;
                                }
                                m.transform_point3a(p)
                            }
                            Point::Chain { a, b, f, p } => skin[*a]
                                .transform_point3a(*p)
                                .lerp(skin[*b].transform_point3a(*p), *f),
                            Point::Limb(k) => k.at(&joint, |i| b.bones[i].matrix3, look, l.r),
                        };
                        b.world.transform_point3a(p).into()
                    })
                    .collect();
                if l.curve {
                    curve(&q, 7)
                } else {
                    bent(&q, l.closed, 0.028 + l.r)
                }
            })
            .collect()
    }
}

impl Limb {
    fn at(
        &self,
        joint: &impl Fn(usize) -> Vec3A,
        turn: impl Fn(usize) -> Mat3A,
        look: Vec3A,
        tube: f32,
    ) -> Vec3A {
        let (p, q) = (joint(self.seg[0]), joint(self.seg[1]));
        let a0 = (q - p).normalize_or(Vec3A::Y);
        let a1 = (joint(self.near[1]) - joint(self.near[0])).normalize_or(a0);
        let axis = a0.lerp(a1, self.w).normalize_or(a0);
        let (m, n) = (turn(self.seg[0]), turn(self.near[0]));
        let flat = |v: Vec3A| (v - axis * axis.dot(v)).normalize_or(v.any_orthonormal_vector());
        let e1 = flat((m * self.e[0]).lerp(n * self.e[2], self.w));
        let e2 = flat((m * self.e[1]).lerp(n * self.e[3], self.w));
        let mut d = flat(e1 * self.phi.cos() + e2 * self.phi.sin());
        let mut out = self.lift + tube * 0.75;
        let mut near = Vec3A::ZERO;
        if self.hug {
            let s = flat(axis.cross(look));
            d = flat(d + s * (3.5 * d.dot(s)));
            // sits a little to the front of the outline
            near = look * tube * 0.9;
            out -= tube * 0.25;
        }
        let turn = d.dot(e2).atan2(d.dot(e1)).rem_euclid(std::f32::consts::TAU);
        let x = turn / std::f32::consts::TAU * DIRS as f32;
        let (i, f) = (x as usize % DIRS, x.fract());
        let r = self.r[i] + (self.r[(i + 1) % DIRS] - self.r[i]) * f;
        p.lerp(q, self.f) + d * (r + out) + near
    }
}

fn num(s: &str) -> f32 {
    s.parse()
        .unwrap_or_else(|_| panic!("a number, not {s}, in a sign"))
}

#[cfg(test)]
mod tests {
    //! `cargo test --release -p gutterglow-client sketch -- --ignored` draws the signs on key poses into out/, without Godot.
    use super::super::HUES;
    use super::super::glass::{GLASS, View, tube};
    use super::*;
    use crate::kit::Tris;
    use gutterglow_stage::lineup;
    use gutterglow_stage::raster::{Look, Pic};
    use gutterglow_stage::show::{Frame, NAMES};

    fn picture(f: &Frame, cast: &Cast, signs: &[Sign], w: usize, h: usize, part: f32) -> Pic {
        let mut pic = Pic::new(w * 2, h * 2);
        let (right, up) = f.eye.axes();
        let v = View {
            eye: f.eye.pos,
            right,
            up,
            px: 0.0,
        };
        for b in &f.fighters {
            let m = &cast.models[b.who];
            let (mut p, mut n) = (vec![], vec![]);
            cast.skin(b, &mut p, &mut n);
            let p: Vec<Vec3> = p.iter().map(|p| b.world.transform_point3(*p)).collect();
            let n: Vec<Vec3> = n.iter().map(|p| b.world.transform_vector3(*p)).collect();
            let look = |c: [f32; 3]| Look {
                color: Vec3::from_array(c),
                clay: false,
                fill: 0.0,
                height: 1.0,
            };
            let a0: Vec<[f32; 4]> = m.a0.iter().map(|a| [0.0, a[1], 0.0, 0.0]).collect();
            pic.mesh(&f.eye, &p, &n, &a0, &m.tris, &look([0.1; 3]));
            for (l, p) in signs[b.who]
                .lines
                .iter()
                .zip(signs[b.who].draw(cast, b, v.eye))
            {
                let mut t = Tris::default();
                tube(&mut t, &p, l.r, [1.0; 3], GLASS, &v, |_| 1.0);
                let pos: Vec<Vec3> = t.v.iter().map(|p| Vec3::new(p.x, p.y, p.z)).collect();
                let nrm: Vec<Vec3> = t.n.iter().map(|p| Vec3::new(p.x, p.y, p.z)).collect();
                let i: Vec<[u32; 3]> =
                    t.i.chunks(3)
                        .map(|c| [c[0] as u32, c[1] as u32, c[2] as u32])
                        .collect();
                let on = l.remnant || l.order < part;
                let c = if on { HUES[b.who][l.gas] } else { [0.03; 3] };
                pic.mesh(
                    &f.eye,
                    &pos,
                    &nrm,
                    &vec![[6.0, 0.0, 0.0, 0.0]; pos.len()],
                    &i,
                    &look(c),
                );
            }
        }
        pic.half()
    }

    #[test]
    #[ignore = "draws pictures"]
    fn sketch() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let cast = Cast::load(|n| {
            std::fs::read(root.join(format!("godot/assets/fighters/{n}.ggf"))).unwrap_or_default()
        })
        .unwrap_or_else(|e| panic!("{e}"));
        let signs: Vec<Sign> = NAMES
            .iter()
            .map(|n| {
                Sign::parse(
                    &std::fs::read_to_string(root.join(format!("godot/assets/signs/{n}.sign")))
                        .unwrap_or_default(),
                )
            })
            .collect();
        let part = std::env::var("FILL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        for (n, f, w, h) in [
            ("sketch_line", lineup::lineup(&cast, 1.0), 1600, 600),
            ("sketch_poses", lineup::poses(&cast, 1.0), 1920, 1080),
        ] {
            picture(&f, &cast, &signs, w, h, part)
                .save(&root.join(format!("out/{n}.png")))
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
}
