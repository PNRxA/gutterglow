//! A small software renderer, only for looking at poses and timing quickly (`cargo run --release --bin peek`).
use crate::camera::Eye;
use glam::{Vec3, Vec4, vec3, vec4};

pub struct Pic {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<Vec3>,
    z: Vec<f32>,
}

pub struct Look {
    pub color: Vec3,
    /// 0 = black with a rim, 1 = grey clay
    pub clay: bool,
    pub fill: f32,
    pub height: f32,
}

impl Pic {
    pub fn new(w: usize, h: usize) -> Self {
        let mut rgb = vec![Vec3::ZERO; w * h];
        for y in 0..h {
            let c = Vec3::splat(0.36 + 0.16 * (y as f32 / h as f32));
            rgb[y * w..(y + 1) * w].fill(c);
        }
        Self {
            w,
            h,
            rgb,
            z: vec![f32::INFINITY; w * h],
        }
    }

    fn tri(&mut self, v: [Vec4; 3], mut f: impl FnMut(f32, f32, f32) -> Vec3) {
        if v.iter().any(|p| p.w < 0.05) {
            return;
        }
        let (w, h) = (self.w as f32, self.h as f32);
        let s = v.map(|p| {
            vec3(
                (p.x / p.w * 0.5 + 0.5) * w,
                (0.5 - p.y / p.w * 0.5) * h,
                1.0 / p.w,
            )
        });
        let area = (s[1].x - s[0].x) * (s[2].y - s[0].y) - (s[2].x - s[0].x) * (s[1].y - s[0].y);
        if area.abs() < 1e-9 {
            return;
        }
        let mm = |g: fn(f32, f32) -> f32, a: f32, b: f32, c: f32| g(g(a, b), c);
        let x0 = mm(f32::min, s[0].x, s[1].x, s[2].x).max(0.0) as usize;
        let x1 = mm(f32::max, s[0].x, s[1].x, s[2].x).min(w - 1.0);
        let y0 = mm(f32::min, s[0].y, s[1].y, s[2].y).max(0.0) as usize;
        let y1 = mm(f32::max, s[0].y, s[1].y, s[2].y).min(h - 1.0);
        if x1 < 0.0 || y1 < 0.0 {
            return;
        }
        for y in y0..=y1 as usize {
            for x in x0..=x1 as usize {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let a = ((s[1].x - px) * (s[2].y - py) - (s[2].x - px) * (s[1].y - py)) / area;
                let b = ((s[2].x - px) * (s[0].y - py) - (s[0].x - px) * (s[2].y - py)) / area;
                let c = 1.0 - a - b;
                if a < -1e-4 || b < -1e-4 || c < -1e-4 {
                    continue;
                }
                let iz = a * s[0].z + b * s[1].z + c * s[2].z;
                let z = 1.0 / iz;
                let i = y * self.w + x;
                if z < self.z[i] {
                    self.z[i] = z;
                    self.rgb[i] = f(a * s[0].z * z, b * s[1].z * z, c * s[2].z * z);
                }
            }
        }
    }

    pub fn mesh(
        &mut self,
        eye: &Eye,
        pos: &[Vec3],
        nrm: &[Vec3],
        a0: &[[f32; 4]],
        tris: &[[u32; 3]],
        look: &Look,
    ) {
        let m = eye.matrix(self.w as f32 / self.h as f32);
        let clip: Vec<Vec4> = pos.iter().map(|p| m * p.extend(1.0)).collect();
        for t in tris {
            let i = t.map(|k| k as usize);
            let part = a0[i[0]][0] as u8;
            self.tri(i.map(|k| clip[k]), |a, b, c| {
                let n = (nrm[i[0]] * a + nrm[i[1]] * b + nrm[i[2]] * c).normalize_or_zero();
                let p = pos[i[0]] * a + pos[i[1]] * b + pos[i[2]] * c;
                let v = (eye.pos - p).normalize();
                let rim = (1.0 - n.dot(v).abs()).powi(4);
                if part == 6 || part == 7 {
                    return look.color * 0.9 + 0.1;
                }
                if look.clay {
                    let l = n.dot(vec3(-0.4, 0.75, 0.55).normalize()) * 0.4 + 0.5;
                    return Vec3::splat(l * 0.8)
                        * if part == 3 {
                            look.color * 0.5 + 0.5
                        } else {
                            Vec3::ONE
                        };
                }
                let h = a0[i[0]][1] * a + a0[i[1]][1] * b + a0[i[2]][1] * c;
                let lit = if h < look.fill {
                    0.35 + 0.4 * n.y.max(0.0)
                } else {
                    0.0
                };
                Vec3::splat(0.01) + look.color * (rim * 0.55 + lit)
            });
        }
    }

    /// A flat box from a to b.
    pub fn block(&mut self, eye: &Eye, a: Vec3, b: Vec3, c: Vec3) {
        let m = eye.matrix(self.w as f32 / self.h as f32);
        let p = |x: f32, y: f32, z: f32| m * vec4(x, y, z, 1.0);
        let top = [
            p(a.x, b.y, a.z),
            p(b.x, b.y, a.z),
            p(b.x, b.y, b.z),
            p(a.x, b.y, b.z),
        ];
        let front = [
            p(a.x, a.y, b.z),
            p(b.x, a.y, b.z),
            p(b.x, b.y, b.z),
            p(a.x, b.y, b.z),
        ];
        for (q, k) in [(top, 1.0), (front, 0.55)] {
            self.tri([q[0], q[1], q[2]], |_, _, _| c * k);
            self.tri([q[0], q[2], q[3]], |_, _, _| c * k);
        }
    }

    /// See-through quad over everything, for trails and marks.
    pub fn glow(&mut self, eye: &Eye, q: [Vec3; 4], c: Vec3, k: f32) {
        let m = eye.matrix(self.w as f32 / self.h as f32);
        let q = q.map(|p| m * p.extend(1.0));
        let z = std::mem::replace(&mut self.z, vec![f32::INFINITY; self.w * self.h]);
        let old = self.rgb.clone();
        let w = self.w;
        let mut hit = Vec::new();
        for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            self.tri(t, |_, _, _| Vec3::splat(-1.0));
        }
        for (i, p) in self.rgb.iter_mut().enumerate() {
            if p.x < 0.0 {
                hit.push((i % w, i / w));
                *p = old[i] * (1.0 - k) + c * k;
            }
        }
        self.z = z;
    }

    /// A disc at a place, radius in metres.
    pub fn dot(&mut self, eye: &Eye, p: Vec3, r: f32, c: Vec3) {
        let m = eye.matrix(self.w as f32 / self.h as f32) * p.extend(1.0);
        if m.w < 0.1 {
            return;
        }
        let (x, y) = (
            (m.x / m.w * 0.5 + 0.5) * self.w as f32,
            (0.5 - m.y / m.w * 0.5) * self.h as f32,
        );
        let r = (r * eye.scale() / m.w * self.h as f32 * 0.5).max(1.2);
        for j in (y - r).max(0.0) as usize..((y + r).max(0.0) as usize + 1).min(self.h) {
            for i in (x - r).max(0.0) as usize..((x + r).max(0.0) as usize + 1).min(self.w) {
                if (i as f32 + 0.5 - x).hypot(j as f32 + 0.5 - y) < r {
                    self.rgb[j * self.w + i] = c;
                }
            }
        }
    }

    pub fn half(&self) -> Self {
        let (w, h) = (self.w / 2, self.h / 2);
        let mut o = Self::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let g = |a: usize, b: usize| self.rgb[(y * 2 + b) * self.w + x * 2 + a];
                o.rgb[y * w + x] = (g(0, 0) + g(1, 0) + g(0, 1) + g(1, 1)) * 0.25;
            }
        }
        o
    }

    pub fn paste(&mut self, o: &Self, x: usize, y: usize) {
        for j in 0..o.h.min(self.h.saturating_sub(y)) {
            for i in 0..o.w.min(self.w.saturating_sub(x)) {
                self.rgb[(y + j) * self.w + x + i] = o.rgb[j * o.w + i];
            }
        }
    }

    /// Digits, letters, dot and minus, 3 x 5 dots doubled.
    pub fn text(&mut self, s: &str, x: usize, y: usize) {
        const G: &[(char, u16)] = &[
            ('0', 0o75557),
            ('1', 0o26227),
            ('2', 0o71747),
            ('3', 0o71717),
            ('4', 0o55711),
            ('5', 0o74717),
            ('6', 0o74757),
            ('7', 0o71111),
            ('8', 0o75757),
            ('9', 0o75717),
            ('.', 0o00002),
            ('-', 0o00700),
            ('a', 0o75755),
            ('b', 0o65656),
            ('c', 0o74447),
            ('d', 0o65556),
            ('e', 0o74747),
            ('f', 0o74744),
            ('g', 0o74557),
            ('h', 0o55755),
            ('i', 0o72227),
            ('j', 0o11157),
            ('k', 0o55655),
            ('l', 0o44447),
            ('m', 0o57755),
            ('n', 0o65555),
            ('o', 0o75557),
            ('p', 0o75744),
            ('q', 0o75571),
            ('r', 0o75655),
            ('s', 0o74717),
            ('t', 0o72222),
            ('u', 0o55557),
            ('v', 0o55552),
            ('w', 0o55775),
            ('x', 0o55255),
            ('y', 0o55722),
            ('z', 0o71247),
            ('_', 0o00007),
        ];
        for (n, ch) in s.chars().enumerate() {
            let Some((_, g)) = G.iter().find(|q| q.0 == ch) else {
                continue;
            };
            for r in 0..5 {
                for c in 0..3 {
                    if g >> (3 * (4 - r) + 2 - c) & 1 == 1 {
                        for k in 0..4 {
                            let (px, py) = (x + n * 8 + c * 2 + k % 2, y + r * 2 + k / 2);
                            if px < self.w && py < self.h {
                                self.rgb[py * self.w + px] = vec3(1.0, 0.95, 0.4);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        let f = std::io::BufWriter::new(std::fs::File::create(path)?);
        let mut e = png::Encoder::new(f, self.w as u32, self.h as u32);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        let b: Vec<u8> = self
            .rgb
            .iter()
            .flat_map(|c| {
                c.to_array()
                    .map(|v| (v.clamp(0.0, 1.0).powf(0.6) * 255.0) as u8)
            })
            .collect();
        e.write_header()?.write_image_data(&b)?;
        Ok(())
    }
}

/// Tiles in rows.
pub fn sheet(tiles: &[Pic], cols: usize) -> Pic {
    let (w, h) = (tiles[0].w, tiles[0].h);
    let mut o = Pic::new(cols * w, tiles.len().div_ceil(cols) * h);
    for (i, t) in tiles.iter().enumerate() {
        o.paste(t, i % cols * w, i / cols * h);
        // hairlines between tiles
        for y in 0..h {
            let (r, ow) = (i / cols * h + y, o.w);
            o.rgb[r * ow + i % cols * w] = Vec3::ONE;
        }
    }
    o
}
