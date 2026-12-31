//! From grey values to curves: blurring, tracing, and the simplifying that turns a mesh's outline into a drawn one.
use gutterglow_stage::{Vec2, ease::hash, vec2};

/// A picture of numbers. Sample (x, y) sits at the middle of its pixel.
#[derive(Clone)]
pub struct Field {
    pub w: usize,
    pub h: usize,
    pub a: Vec<f32>,
}

impl Field {
    pub fn new(w: usize, h: usize, v: f32) -> Self {
        Self {
            w,
            h,
            a: vec![v; w * h],
        }
    }
    pub fn by(w: usize, h: usize, f: impl Fn(usize) -> f32) -> Self {
        Self {
            w,
            h,
            a: (0..w * h).map(f).collect(),
        }
    }
    /// Value between the samples; the border goes on outside.
    pub fn at(&self, p: Vec2) -> f32 {
        let x = (p.x - 0.5).clamp(0.0, self.w as f32 - 1.001);
        let y = (p.y - 0.5).clamp(0.0, self.h as f32 - 1.001);
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x.fract(), y.fract());
        let k = j * self.w + i;
        let a = self.a[k] + (self.a[k + 1] - self.a[k]) * u;
        let b = self.a[k + self.w] + (self.a[k + self.w + 1] - self.a[k + self.w]) * u;
        a + (b - a) * v
    }
    pub fn cell(&self, p: Vec2) -> usize {
        let x = p.x.clamp(0.0, self.w as f32 - 1.0) as usize;
        let y = p.y.clamp(0.0, self.h as f32 - 1.0) as usize;
        y * self.w + x
    }
    /// Close to a Gaussian of this sigma: three boxes.
    pub fn blur(&mut self, sigma: f32) {
        let r = ((4.0 * sigma * sigma + 1.0).sqrt() * 0.5 - 0.5).max(0.0);
        if r < 0.05 {
            return;
        }
        let (n, f) = (r as usize, r.fract());
        let norm = 1.0 / (2.0 * r + 1.0);
        let mut line = vec![0.0; self.w.max(self.h)];
        let mut pass = |a: &mut [f32], start: usize, step: usize, len: usize| {
            for (i, l) in line[..len].iter_mut().enumerate() {
                *l = a[start + i * step];
            }
            let g = |i: isize| line[i.clamp(0, len as isize - 1) as usize];
            let mut s: f32 = (-(n as isize)..=n as isize).map(g).sum();
            for i in 0..len as isize {
                let m = n as isize;
                a[start + i as usize * step] = (s + f * (g(i - m - 1) + g(i + m + 1))) * norm;
                s += g(i + m + 1) - g(i - m);
            }
        };
        for _ in 0..3 {
            for y in 0..self.h {
                pass(&mut self.a, y * self.w, 1, self.w);
            }
            for x in 0..self.w {
                pass(&mut self.a, x, self.w, self.h);
            }
        }
    }

    /// Closed curves round everything above `iso`; holes run the other way round.
    pub fn trace(&self, iso: f32) -> Vec<Vec<Vec2>> {
        let (w, h) = (self.w + 2, self.h + 2);
        let g = |x: usize, y: usize| {
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                iso - 0.5
            } else {
                self.a[(y - 1) * self.w + x - 1]
            }
        };
        // an edge to the right of a sample has its number, an edge down from it number + n
        let n = w * h;
        let mut next = vec![u32::MAX; 2 * n];
        let mut starts = vec![];
        for y in 0..h - 1 {
            for x in 0..w - 1 {
                let c = [g(x, y), g(x + 1, y), g(x + 1, y + 1), g(x, y + 1)].map(|v| v > iso);
                let k = usize::from(c[0])
                    | usize::from(c[1]) << 1
                    | usize::from(c[2]) << 2
                    | usize::from(c[3]) << 3;
                if k == 0 || k == 15 {
                    continue;
                }
                let i = y * w + x;
                let e = [i, n + i + 1, i + w, n + i];
                // inside stays on the same hand everywhere
                let s: &[(usize, usize)] = match k {
                    1 => &[(0, 3)],
                    2 => &[(1, 0)],
                    3 => &[(1, 3)],
                    4 => &[(2, 1)],
                    5 => &[(0, 1), (2, 3)],
                    6 => &[(2, 0)],
                    7 => &[(2, 3)],
                    8 => &[(3, 2)],
                    9 => &[(0, 2)],
                    10 => &[(1, 2), (3, 0)],
                    11 => &[(1, 2)],
                    12 => &[(3, 1)],
                    13 => &[(0, 1)],
                    _ => &[(3, 0)],
                };
                for (a, b) in s {
                    next[e[*a]] = e[*b] as u32;
                    starts.push(e[*a] as u32);
                }
            }
        }
        let place = |e: usize| {
            let (i, down) = if e >= n { (e - n, true) } else { (e, false) };
            let (x, y) = (i % w, i / w);
            let a = g(x, y);
            let b = if down { g(x, y + 1) } else { g(x + 1, y) };
            let t = ((iso - a) / (b - a)).clamp(0.0, 1.0);
            let p = vec2(x as f32 - 0.5, y as f32 - 0.5);
            p + if down { vec2(0.0, t) } else { vec2(t, 0.0) }
        };
        let mut out = vec![];
        for s in starts {
            let mut e = s as usize;
            if next[e] == u32::MAX {
                continue;
            }
            let mut l = vec![];
            while next[e] != u32::MAX {
                l.push(place(e));
                let q = next[e] as usize;
                next[e] = u32::MAX;
                e = q;
            }
            if l.len() > 3 {
                out.push(l);
            }
        }
        out
    }
}

pub fn area(p: &[Vec2]) -> f32 {
    (0..p.len())
        .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]))
        .sum::<f32>()
        * 0.5
}
pub fn length(p: &[Vec2]) -> f32 {
    p.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// A drawn curve: many points, and which of them are corners.
#[derive(Clone, Default)]
pub struct Curve {
    pub p: Vec<Vec2>,
    pub corner: Vec<bool>,
    pub closed: bool,
}

fn peucker(p: &[Vec2], a: usize, b: usize, eps: f32, keep: &mut [bool]) {
    let mut st = vec![(a, b)];
    let n = p.len();
    while let Some((a, b)) = st.pop() {
        if b <= a + 1 {
            continue;
        }
        let (u, v) = (p[a % n], p[b % n]);
        let d = v - u;
        let l = d.length().max(1e-6);
        let (mut far, mut at) = (0.0, a);
        for i in a + 1..b {
            let e = p[i % n] - u;
            let t = e.dot(d) / (l * l);
            let x = if t < 0.0 {
                e.length()
            } else if t > 1.0 {
                p[i % n].distance(v)
            } else {
                e.perp_dot(d).abs() / l
            };
            if x > far {
                (far, at) = (x, i);
            }
        }
        if far > eps {
            keep[at % n] = true;
            st.push((a, at));
            st.push((at, b));
        }
    }
}

/// What the hand does with an outline: few points, straights against curves, corners a little sharper than they are.
/// `eps`: how far the drawing may leave the model; `shake`: how much two drawings of the same thing differ.
pub fn redraw(p: &[Vec2], closed: bool, eps: f32, shake: f32, seed: u32) -> Curve {
    if p.len() < 3 {
        return Curve::default();
    }
    let n = p.len();
    let mut keep = vec![false; n];
    if closed {
        // the far ends of the shape are always kept, so that drawings of a series agree
        let c = p.iter().sum::<Vec2>() / n as f32;
        let far = |q: Vec2| {
            (0..n)
                .max_by(|a, b| p[*a].distance(q).total_cmp(&p[*b].distance(q)))
                .unwrap_or(0)
        };
        let a = far(c);
        let b = far(p[a]);
        let (a, b) = (a.min(b), a.max(b));
        keep[a] = true;
        keep[b] = true;
        peucker(p, a, b, eps, &mut keep);
        peucker(p, b, a + n, eps, &mut keep);
    } else {
        keep[0] = true;
        keep[n - 1] = true;
        peucker(p, 0, n - 1, eps, &mut keep);
    }
    let mut v: Vec<Vec2> = (0..n).filter(|i| keep[*i]).map(|i| p[i]).collect();
    let m = v.len();
    if m < 3 && closed {
        return Curve::default();
    }
    for (i, q) in v.iter_mut().enumerate() {
        let k = seed.wrapping_mul(7919).wrapping_add(i as u32 * 2);
        *q += (vec2(hash(k), hash(k + 1)) - 0.5) * 2.0 * shake;
    }
    let mut out = Curve {
        closed,
        ..Curve::default()
    };
    for i in 0..m {
        if !closed && (i == 0 || i == m - 1) {
            out.p.push(v[i]);
            out.corner.push(true);
            continue;
        }
        let (a, b, c) = (v[(i + m - 1) % m], v[i], v[(i + 1) % m]);
        let (d, e) = (b - a, c - b);
        let (ld, le) = (d.length(), e.length());
        let turn = d.angle_to(e).abs();
        if turn > 0.95 && ld.min(le) > eps * 2.0 {
            let push = (d / ld.max(1e-6) - e / le.max(1e-6)) * eps * 0.45;
            out.p.push(b + push);
            out.corner.push(true);
            continue;
        }
        // the middle of long sides stays straight, the bend sits near the point
        let r = |l: f32| (l * 0.5).min(eps * 9.0 + l * 0.22);
        let (s, t) = (
            b - d / ld.max(1e-6) * r(ld),
            b + e / le.max(1e-6) * r(le),
        );
        let b = b + (b - (s + t) * 0.5) * 0.35;
        for j in 0..=6 {
            let u = j as f32 / 6.0;
            out.p.push(s.lerp(b, u).lerp(b.lerp(t, u), u));
            out.corner.push(false);
        }
    }
    out
}

impl Curve {
    /// Cut at the corners, and long runs once more in between.
    pub fn strokes(&self, longest: f32) -> Vec<Vec<Vec2>> {
        let n = self.p.len();
        if n < 2 {
            return vec![];
        }
        let first = self.corner.iter().position(|c| *c).unwrap_or(0);
        let mut out = vec![];
        let mut cur = vec![self.p[first]];
        let mut l = 0.0;
        let end = if self.closed { n } else { n - 1 - first };
        for k in 1..=end {
            let i = (first + k) % n;
            let q = self.p[i];
            l += cur.last().map_or(0.0, |p| p.distance(q));
            cur.push(q);
            if self.corner[i] || l > longest || k == end {
                if cur.len() > 1 {
                    out.push(std::mem::replace(&mut cur, vec![q]));
                }
                l = 0.0;
            }
        }
        out
    }
    pub fn moved(&self, d: Vec2) -> Vec<Vec2> {
        self.p.iter().map(|p| *p + d).collect()
    }
}
