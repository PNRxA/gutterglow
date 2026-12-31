//! Paper, brush and paint: filled shapes with exact edges, strokes with pressure and bristles, colours that are not flat.
//! Colours are what a painting program shows (sRGB, 0..1); layers mix as it would mix them.
use gutterglow_stage::{Vec2, ease::hash, vec2};

pub type Rgb = [f32; 3];

pub const fn rgb(h: u32) -> Rgb {
    [
        ((h >> 16) & 255) as f32 / 255.0,
        ((h >> 8) & 255) as f32 / 255.0,
        (h & 255) as f32 / 255.0,
    ]
}
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn h2(x: i32, y: i32, s: u32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add(s.wrapping_mul(0xC2B2_AE3D));
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) & 0xffff) as f32 / 65535.0
}
/// Smooth noise 0..1, one bump per unit.
pub fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (i, j) = (i as i32, j as i32);
    let a = h2(i, j, s) * (1.0 - u) + h2(i + 1, j, s) * u;
    let b = h2(i, j + 1, s) * (1.0 - u) + h2(i + 1, j + 1, s) * u;
    a * (1.0 - v) + b * v
}
pub fn fbm(x: f32, y: f32, s: u32) -> f32 {
    noise(x, y, s) * 0.55
        + noise(x * 2.1, y * 2.1, s + 1) * 0.3
        + noise(x * 4.3, y * 4.3, s + 2) * 0.15
}

/// How much of each pixel is covered, in a window of the canvas.
pub struct Mask {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub a: Vec<f32>,
}

/// A brush full of ink, or not so full.
#[derive(Clone, Copy)]
pub struct Brush {
    /// 0 wet, 1 almost only bristle marks
    pub dry: f32,
    /// the last part of the stroke runs dry
    pub fade: f32,
    /// unevenness of the edge
    pub rough: f32,
    pub seed: u32,
}
impl Brush {
    pub fn wet(seed: u32) -> Self {
        Self {
            dry: 0.0,
            fade: 0.0,
            rough: 0.12,
            seed,
        }
    }
    pub fn dry(seed: u32, dry: f32, fade: f32) -> Self {
        Self {
            dry,
            fade,
            rough: 0.25,
            seed,
        }
    }
}

impl Mask {
    pub fn window(lo: Vec2, hi: Vec2, w: usize, h: usize) -> Self {
        let x = lo.x.floor().clamp(0.0, w as f32) as usize;
        let y = lo.y.floor().clamp(0.0, h as f32) as usize;
        let x1 = hi.x.ceil().clamp(x as f32, w as f32) as usize;
        let y1 = hi.y.ceil().clamp(y as f32, h as f32) as usize;
        Self {
            x,
            y,
            w: x1 - x,
            h: y1 - y,
            a: vec![0.0; (x1 - x) * (y1 - y)],
        }
    }

    /// Filled loops; those that run the other way round are holes.
    pub fn poly<P: AsRef<[Vec2]>>(loops: &[P], w: usize, h: usize) -> Self {
        let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for p in loops.iter().flat_map(|l| l.as_ref()) {
            lo = lo.min(*p);
            hi = hi.max(*p);
        }
        if lo.x > hi.x || !lo.is_finite() || !hi.is_finite() {
            return Self::window(Vec2::ZERO, Vec2::ZERO, w, h);
        }
        let mut m = Self::window(lo, hi + 1.0, w, h);
        if m.w == 0 || m.h == 0 {
            return m;
        }
        let (mw, mh) = (m.w as f32, m.h as f32);
        let o = vec2(m.x as f32, m.y as f32);
        let row = m.w + 2;
        let mut acc = vec![0.0f32; row * m.h];
        for l in loops {
            let l = l.as_ref();
            for i in 0..l.len() {
                let (p, q) = (l[i] - o, l[(i + 1) % l.len()] - o);
                if p.y == q.y {
                    continue;
                }
                let (dir, a, b) = if p.y < q.y { (1.0, p, q) } else { (-1.0, q, p) };
                let k = (b.x - a.x) / (b.y - a.y);
                let (y0, y1) = (a.y.max(0.0), b.y.min(mh));
                let mut y = y0;
                while y < y1 {
                    let j = y.floor();
                    let e = (j + 1.0).min(y1);
                    let dy = (e - y) * dir;
                    let (xa, xb) = (a.x + (y - a.y) * k, a.x + (e - a.y) * k);
                    let (xa, xb) = (xa.min(xb).clamp(0.0, mw), xa.max(xb).clamp(0.0, mw));
                    let r = &mut acc[j as usize * row..(j as usize + 1) * row];
                    let (ia, ib) = (xa as usize, xb.ceil() as usize);
                    if ib <= ia + 1 {
                        let c = (xa + xb) * 0.5 - ia as f32;
                        r[ia] += dy * (1.0 - c);
                        r[ia + 1] += dy * c;
                    } else {
                        // spread over the pixels it crosses
                        let s = 1.0 / (xb - xa);
                        let mut done = 0.0;
                        for (i, c) in r[ia..=ib].iter_mut().enumerate() {
                            let x = (ia + i) as f32;
                            // covered share of pixel i, to the right of the line
                            let f = |t: f32| {
                                let t = t.clamp(xa, xb);
                                (t - xa) * (t - xa) * 0.5 * s
                            };
                            let full = f(x + 1.0) - f(x) + (x + 1.0 - xb.max(x)).max(0.0);
                            *c += dy * (full - done);
                            done = full;
                        }
                    }
                    y = e;
                    if e >= y1 {
                        break;
                    }
                }
            }
        }
        for y in 0..m.h {
            let mut s = 0.0;
            for x in 0..m.w {
                s += acc[y * row + x];
                m.a[y * m.w + x] = s.abs().min(1.0);
            }
        }
        m
    }

    pub fn strokes(s: &[(Vec<(Vec2, f32)>, Brush)], w: usize, h: usize) -> Self {
        let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
        for (p, r) in s.iter().flat_map(|s| &s.0) {
            lo = lo.min(*p - *r * 1.3 - 1.5);
            hi = hi.max(*p + *r * 1.3 + 1.5);
        }
        if lo.x > hi.x || !lo.is_finite() || !hi.is_finite() {
            return Self::window(Vec2::ZERO, Vec2::ZERO, w, h);
        }
        let mut m = Self::window(lo, hi, w, h);
        for (p, b) in s {
            m.stroke(p, b);
        }
        m
    }

    /// Adds one stroke: points with half widths.
    pub fn stroke(&mut self, pts: &[(Vec2, f32)], b: &Brush) {
        if self.w == 0 || self.h == 0 {
            return;
        }
        let o = vec2(self.x as f32, self.y as f32);
        let all: f32 = pts.windows(2).map(|w| w[0].0.distance(w[1].0)).sum();
        let big = pts.iter().map(|p| p.1).fold(0.0, f32::max).max(0.4);
        let hairs = (big * 0.9).clamp(2.0, 12.0);
        let mut s0 = 0.0;
        for q in pts.windows(2) {
            let ((p0, w0), (p1, w1)) = ((q[0].0 - o, q[0].1), (q[1].0 - o, q[1].1));
            let d = p1 - p0;
            let l = d.length();
            if l < 1e-4 {
                continue;
            }
            let r = w0.max(w1) * (1.0 + b.rough) + 1.0;
            let (x0, x1) = (
                (p0.x.min(p1.x) - r).max(0.0),
                (p0.x.max(p1.x) + r).min(self.w as f32),
            );
            let (y0, y1) = (
                (p0.y.min(p1.y) - r).max(0.0),
                (p0.y.max(p1.y) + r).min(self.h as f32),
            );
            for y in y0 as usize..y1.ceil().max(0.0) as usize {
                for x in x0 as usize..x1.ceil().max(0.0) as usize {
                    let e = vec2(x as f32 + 0.5, y as f32 + 0.5) - p0;
                    let t = (e.dot(d) / (l * l)).clamp(0.0, 1.0);
                    let dist = (e - d * t).length();
                    if dist > r {
                        continue;
                    }
                    let side = d.perp_dot(e).signum();
                    let s = s0 + t * l;
                    let mut wd = w0 + (w1 - w0) * t;
                    if b.rough > 0.0 {
                        let n = noise(s / (big * 1.7 + 3.0), side * 3.0, b.seed) - 0.5;
                        wd *= 1.0 + 1.6 * b.rough * n;
                    }
                    let mut c = (wd - dist + 0.5).clamp(0.0, 1.0) * (wd * 1.6).min(1.0);
                    let dry = b.dry + b.fade * smooth(0.35, 1.0, s / all.max(1.0));
                    if dry > 0.0 && c > 0.0 {
                        let v = d.perp_dot(e) / l / big;
                        let g = noise(v * hairs, s / (big * 5.0 + 6.0), b.seed ^ 77) * 0.7
                            + noise(v * hairs * 2.3, s / (big * 1.6 + 2.0), b.seed ^ 91) * 0.3;
                        c *= smooth(dry - 0.13, dry + 0.1, g + 0.12);
                    }
                    let a = &mut self.a[y * self.w + x];
                    *a = a.max(c);
                }
            }
            s0 += l;
        }
    }
}

/// A picture in the making; colours multiplied by alpha.
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 4]>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            px: vec![[0.0; 4]; w * h],
        }
    }
    pub fn lay(&mut self, m: &Mask, alpha: f32, c: impl Fn(f32, f32) -> Rgb) {
        for y in 0..m.h {
            for x in 0..m.w {
                let a = m.a[y * m.w + x] * alpha;
                if a > 0.002 {
                    let (px, py) = (x + m.x, y + m.y);
                    let c = c(px as f32, py as f32);
                    let d = &mut self.px[py * self.w + px];
                    for i in 0..3 {
                        d[i] = d[i] * (1.0 - a) + c[i] * a;
                    }
                    d[3] = d[3] * (1.0 - a) + a;
                }
            }
        }
    }
    /// Takes away.
    pub fn cut(&mut self, m: &Mask) {
        for y in 0..m.h {
            for x in 0..m.w {
                let k = 1.0 - m.a[y * m.w + x];
                self.px[(y + m.y) * self.w + x + m.x]
                    .iter_mut()
                    .for_each(|v| *v *= k);
            }
        }
    }
    pub fn fill<P: AsRef<[Vec2]>>(&mut self, loops: &[P], alpha: f32, c: impl Fn(f32, f32) -> Rgb) {
        let m = Mask::poly(loops, self.w, self.h);
        self.lay(&m, alpha, c);
    }
    pub fn stroke(&mut self, p: &[(Vec2, f32)], b: Brush, alpha: f32, c: Rgb) {
        let m = Mask::strokes(&[(p.to_vec(), b)], self.w, self.h);
        self.lay(&m, alpha, |_, _| c);
    }
    /// Straight alpha, eight bits; colour reaches a little under the transparent edge.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.px.len() * 4);
        for p in &self.px {
            let k = if p[3] > 0.001 { 255.0 / p[3] } else { 0.0 };
            out.extend([
                (p[0] * k + 0.5) as u8,
                (p[1] * k + 0.5) as u8,
                (p[2] * k + 0.5) as u8,
                (p[3] * 255.0 + 0.5) as u8,
            ]);
        }
        out
    }
    pub fn over(&mut self, o: &Self, x0: i32, y0: i32) {
        for y in 0..o.h as i32 {
            for x in 0..o.w as i32 {
                let (px, py) = (x + x0, y + y0);
                if px < 0 || py < 0 || px >= self.w as i32 || py >= self.h as i32 {
                    continue;
                }
                let s = o.px[y as usize * o.w + x as usize];
                let d = &mut self.px[py as usize * self.w + px as usize];
                for i in 0..4 {
                    d[i] = d[i] * (1.0 - s[3]) + s[i];
                }
            }
        }
    }
    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        let f = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().map_err(|e| e.to_string())?;
        w.write_image_data(&self.bytes()).map_err(|e| e.to_string())
    }
}

/// Paint that was brushed on: lighter and darker in streaks along `dir`, a little blotchy. `s`: size of a brush mark.
pub fn gouache(c: Rgb, x: f32, y: f32, dir: Vec2, s: f32, seed: u32) -> Rgb {
    let (u, v) = (x * dir.x + y * dir.y, x * -dir.y + y * dir.x);
    let a = noise(u / (s * 7.0), v / (s * 0.55), seed) - 0.5;
    let b = noise(x / (s * 5.0), y / (s * 5.0), seed + 5) - 0.5;
    let k = 1.0 + 0.16 * a + 0.12 * b;
    [c[0] * k + 0.02 * b, c[1] * k, c[2] * (k - 0.05 * b)]
}

/// A row of points with the pressure of one stroke: in, swell, out.
pub fn pressed(p: &[Vec2], w: f32, tip_in: f32, tip_out: f32, seed: u32) -> Vec<(Vec2, f32)> {
    let all: f32 = p
        .windows(2)
        .map(|q| q[0].distance(q[1]))
        .sum::<f32>()
        .max(1e-3);
    let mut s = 0.0;
    let mid = 0.35 + 0.3 * hash(seed);
    (0..p.len())
        .map(|i| {
            if i > 0 {
                s += p[i - 1].distance(p[i]);
            }
            let t = s / all;
            let k = (t / tip_in.max(1e-3)).min(1.0).powf(0.7)
                * ((1.0 - t) / tip_out.max(1e-3)).clamp(0.0, 1.0).powf(0.7);
            let belly = 1.0 - 0.45 * ((t - mid) / mid.max(1.0 - mid)).powi(2);
            (p[i], w * k * belly)
        })
        .collect()
}
