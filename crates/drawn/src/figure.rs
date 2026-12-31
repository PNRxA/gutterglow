//! One drawing of a fighter. The posed mesh is only the model that sits for it: its outline is traced, simplified and
//! inked with strokes; light goes in as painted shapes that stop short of the line.
use crate::brush::{Brush, Canvas, Mask, Rgb, gouache, mix, noise, pressed, rgb, smooth};
use crate::geom::{Curve, Field, area, length, redraw};
use gutterglow_stage::camera::Eye;
use gutterglow_stage::ease::hash;
use gutterglow_stage::mesh::Model;
use gutterglow_stage::{Vec2, Vec3, vec2, vec3};

pub const INK: Rgb = rgb(0x0b0910);
/// the air behind everybody, also used to cut a figure free from what is behind it
pub const HAZE: Rgb = rgb(0x9c9189);

/// The pots of paint of a fighter, dark to light; `other` is the second colour.
#[derive(Clone, Copy)]
pub struct Pots {
    pub shade: Rgb,
    pub base: Rgb,
    pub light: Rgb,
    pub other: Rgb,
    /// lines and rims on the black, while empty
    pub line: Rgb,
    /// planes towards the light, while empty
    pub plane: Rgb,
}
pub const POTS: [Pots; 4] = [
    Pots {
        shade: rgb(0x2a4fd8),
        base: rgb(0x12d3ee),
        light: rgb(0xc4fff4),
        other: rgb(0x8a3df0),
        line: rgb(0x3fb4c9),
        plane: rgb(0x20283c),
    },
    Pots {
        shade: rgb(0xd8261e),
        base: rgb(0xff7a12),
        light: rgb(0xffe07a),
        other: rgb(0xffc21a),
        line: rgb(0xd97a2c),
        plane: rgb(0x241719),
    },
    Pots {
        shade: rgb(0x8a12b0),
        base: rgb(0xff2fa6),
        light: rgb(0xffc4e4),
        other: rgb(0xe0121e),
        line: rgb(0xd04a9c),
        plane: rgb(0x301c34),
    },
    Pots {
        shade: rgb(0x0f9a7c),
        base: rgb(0xaef01c),
        light: rgb(0xf4ffb0),
        other: rgb(0x00c8a0),
        line: rgb(0x94bf35),
        plane: rgb(0x222c22),
    },
];

/// How this drawing is to look.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    pub fill: f32,
    /// light has just gone in: the edge of the paint runs hot
    pub gulp: f32,
    /// the drawing on contact: pale body, ink lines
    pub flash: bool,
    /// 0..1, hotter paint
    pub over: f32,
    pub seed: u32,
    /// only the weapon, thinly: one of the multiples of a smear
    pub ghost: bool,
}

/// A finished drawing on its own transparent sheet; `at` is the sheet's corner in the picture it was drawn for.
pub struct Cel {
    pub sheet: Canvas,
    pub at: Vec2,
    /// size of the figure's metre in pixels
    pub metre: f32,
}

/// World to pixels.
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Eye,
    pub size: Vec2,
    right: Vec3,
    up: Vec3,
    fwd: Vec3,
    k: f32,
}
impl View {
    pub fn new(eye: Eye, size: Vec2) -> Self {
        let (right, up) = eye.axes();
        Self {
            eye,
            size,
            right,
            up,
            fwd: (eye.at - eye.pos).normalize(),
            k: eye.scale() * size.y * 0.5,
        }
    }
    /// Pixel and depth.
    pub fn to(&self, p: Vec3) -> (Vec2, f32) {
        let d = p - self.eye.pos;
        let z = d.dot(self.fwd).max(0.05);
        let m = self.k / z;
        (
            vec2(
                self.size.x * 0.5 + d.dot(self.right) * m,
                self.size.y * 0.5 - d.dot(self.up) * m,
            ),
            z,
        )
    }
    pub fn px(&self, p: Vec3) -> Vec2 {
        self.to(p).0
    }
    /// The place at depth z that shows at this pixel.
    pub fn back(&self, p: Vec2, z: f32) -> Vec3 {
        let m = z / self.k;
        self.eye.pos + self.fwd * z + self.right * ((p.x - self.size.x * 0.5) * m)
            - self.up * ((p.y - self.size.y * 0.5) * m)
    }
    pub fn metre(&self, p: Vec3) -> f32 {
        self.k / self.to(p).1
    }
}

const EYES: u8 = 50;
const MARK: u8 = 51;
const CLOTH: u8 = 40;
const WEAPON: u8 = 41;

/// What belongs together in a drawing, from the bone's name.
fn group(bone: &str, part: u8) -> u8 {
    match part {
        3 => return CLOTH,
        4 => return WEAPON,
        6 => return EYES,
        7 => return MARK,
        _ => {}
    }
    let side = if bone.starts_with('l') { 10 } else { 0 };
    let b = bone.trim_start_matches(['l', 'r']);
    match b {
        "head" | "neck" => 1,
        "uparm" => 2 + side,
        "fore" => 3 + side,
        "hand" => 4 + side,
        "thigh" => 5 + side,
        "shin" => 6 + side,
        "foot" | "toe" | "toeend" => 7 + side,
        _ if b.starts_with("f") || b.starts_with("th") => {
            let n = b.as_bytes().get(1).map_or(0, |c| c % 8);
            20 + side + n
        }
        _ if bone.contains("cable") || bone.contains("feeler") || bone.contains("tail") => 42,
        _ if bone.contains("wing") || bone.contains("coat") || bone.contains("link") => CLOTH,
        _ => 0,
    }
}

/// Groups of all vertices, worked out once per model.
pub fn groups(m: &Model) -> Vec<u8> {
    (0..m.pos.len())
        .map(|i| {
            let k = (0..4)
                .max_by(|a, b| m.weight[i][*a].total_cmp(&m.weight[i][*b]))
                .unwrap_or(0);
            group(&m.bones[m.bone[i][k] as usize].name, m.a0[i][0] as u8)
        })
        .collect()
}

fn swung(g: u8, fist: bool) -> bool {
    g == WEAPON || g == MARK || fist && matches!(g, 3 | 4 | 20..=29)
}

struct Sight {
    w: usize,
    h: usize,
    z: Vec<f32>,
    /// 0 nothing, else group + 1
    g: Vec<u8>,
    n: Vec<Vec3>,
    /// height, openness
    hgt: Vec<f32>,
    open: Vec<f32>,
    /// plates, belts, blades: edges that a pen would follow
    hard: Vec<bool>,
}

fn look_at(
    m: &Model,
    gr: &[u8],
    ghost: bool,
    p: &[(Vec2, f32)],
    nrm: &[Vec3],
    w: usize,
    h: usize,
) -> Sight {
    let mut s = Sight {
        w,
        h,
        z: vec![f32::MAX; w * h],
        g: vec![0; w * h],
        n: vec![Vec3::ZERO; w * h],
        hgt: vec![0.0; w * h],
        open: vec![1.0; w * h],
        hard: vec![false; w * h],
    };
    for t in &m.tris {
        let [i, j, k] = t.map(|x| x as usize);
        if ghost && (!swung(gr[i], m.name == "brunt") || gr[i] == WEAPON && m.a0[i][1] < 0.86) {
            continue;
        }
        let (a, b, c) = (p[i].0, p[j].0, p[k].0);
        let ar = (b - a).perp_dot(c - a);
        if ar.abs() < 1e-5 {
            continue;
        }
        let lo = a.min(b).min(c).max(Vec2::ZERO);
        let hi = a.max(b).max(c).min(vec2(w as f32 - 1.0, h as f32 - 1.0));
        if lo.x > hi.x || lo.y > hi.y {
            continue;
        }
        for y in lo.y as usize..=hi.y as usize {
            for x in lo.x as usize..=hi.x as usize {
                let q = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let u = (b - q).perp_dot(c - q) / ar;
                let v = (c - q).perp_dot(a - q) / ar;
                let r = 1.0 - u - v;
                if u < -0.001 || v < -0.001 || r < -0.001 {
                    continue;
                }
                let z = p[i].1 * u + p[j].1 * v + p[k].1 * r;
                let o = y * w + x;
                if z >= s.z[o] {
                    continue;
                }
                s.z[o] = z;
                s.g[o] = gr[i] + 1;
                s.n[o] = nrm[i] * u + nrm[j] * v + nrm[k] * r;
                s.hard[o] = matches!(m.a0[i][0] as u8, 4 | 5 | 8);
                s.hgt[o] = m.a0[i][1] * u + m.a0[j][1] * v + m.a0[k][1] * r;
                s.open[o] = m.a1[i][0] * u + m.a1[j][0] * v + m.a1[k][0] * r;
            }
        }
    }
    s
}

/// Blurs a value over the figure only, so that nothing creeps in from outside.
fn soft(v: &mut Field, inside: &Field, sigma: f32) {
    let mut n = inside.clone();
    for (a, i) in v.a.iter_mut().zip(&inside.a) {
        *a *= i;
    }
    v.blur(sigma);
    n.blur(sigma);
    for (a, i) in v.a.iter_mut().zip(&n.a) {
        *a /= i.max(1e-3);
    }
}

/// `pos`, `nrm` in the world. `gr` from `groups`.
pub fn draw(
    m: &Model,
    who: usize,
    gr: &[u8],
    pos: &[Vec3],
    nrm: &[Vec3],
    view: &View,
    look: &Look,
) -> Option<Cel> {
    let pot = POTS[who];
    let mut p: Vec<(Vec2, f32)> = pos.iter().map(|p| view.to(*p)).collect();
    let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
    for q in &p {
        lo = lo.min(q.0);
        hi = hi.max(q.0);
    }
    let c = pos.iter().sum::<Vec3>() / pos.len() as f32;
    let metre = view.metre(c);
    // the sheet covers the figure where it is in or near the picture
    let edge = view.size * 0.12;
    lo = lo.max(-edge);
    hi = hi.min(view.size + edge);
    if hi.x - lo.x < 4.0 || hi.y - lo.y < 4.0 {
        return None;
    }
    // weight of the line: goes with the picture, a little with the figure
    let hp = view.size.y / 720.0;
    let lw = hp * (2.1 * (metre / (150.0 * hp)).powf(0.55)).clamp(1.5, 4.2);
    let pad = lw * 8.0 + 4.0;
    let at = (lo - pad).floor();
    let sheet = (hi + pad - at).ceil();
    let (sw, sh) = (sheet.x as usize, sheet.y as usize);
    // the model is looked at in less detail than the drawing has
    let q = (560.0 / sheet.x.max(sheet.y)).min(1.0);
    let (w, h) = (
        (sheet.x * q).ceil() as usize + 1,
        (sheet.y * q).ceil() as usize + 1,
    );
    for v in &mut p {
        v.0 = (v.0 - at) * q;
    }
    let s = look_at(m, gr, look.ghost, &p, nrm, w, h);
    let me = metre * q;
    let l1 = lw * q;
    let inside = Field::by(w, h, |i| f32::from(s.g[i] > 0));

    // outline: big forms lose their bumps, thin things keep their points
    let thin = |g: u8| g > 0 && matches!(g - 1, 1 | 4 | 14 | 20..=39 | 40..);
    let thin = |i: usize| s.g[i] > 0 && (thin(s.g[i]) || s.hard[i]);
    let mut body = Field::by(w, h, |i| f32::from(s.g[i] > 0 && !thin(i)));
    let mut near = Field::by(w, h, |i| f32::from(thin(i)));
    near.blur((me * 0.035).max(1.0));
    let mut fine = Field::by(w, h, |i| f32::from(s.g[i] > 0 && near.a[i] > 0.02));
    body.blur((me * 0.028).max(0.7));
    fine.blur((me * 0.006).max(0.55));
    let whole = Field::by(w, h, |i| {
        let k = smooth(0.02, 0.2, near.a[i]);
        body.a[i].max(fine.a[i]).max((body.a[i] + fine.a[i]) * k)
    });
    let up = |v: Vec<Vec2>| -> Vec<Vec2> { v.into_iter().map(|p| p / q).collect() };
    let eps = (metre * 0.009).max(0.9);
    let shake = eps * 0.22;
    let line = |f: &Field, iso: f32, least: f32, eps: f32, salt: u32| -> Vec<Curve> {
        f.trace(iso)
            .into_iter()
            .map(up)
            .filter(|l| area(l).abs() > least)
            .enumerate()
            .map(|(i, l)| {
                redraw(
                    &l,
                    true,
                    eps,
                    shake,
                    look.seed.wrapping_mul(31) + salt * 101 + i as u32,
                )
            })
            .filter(|c| c.p.len() > 2)
            .collect()
    };
    let small = metre * metre * 0.0012;
    let outline = line(&whole, 0.5, small, eps, 1);
    let shape: Vec<&[Vec2]> = outline.iter().map(|c| &c.p[..]).collect();

    // light on the form, in large simple planes
    let key = vec3(-0.50, 0.72, 0.48).normalize();
    let mut lit = Field::by(w, h, |i| {
        if s.g[i] == 0 {
            return 0.0;
        }
        let mut n = s.n[i].normalize_or_zero();
        let v = view.fwd;
        if n.dot(v) > 0.0 {
            n = -n;
        }
        let crease = 1.0 - s.open[i];
        // iron takes less light than skin
        n.dot(key) - crease * crease * 0.9 - if s.hard[i] { 0.16 } else { 0.0 }
    });
    // each piece for itself, so that an arm in front keeps its own light
    let mut kinds: Vec<u8> = s.g.clone();
    kinds.sort_unstable();
    kinds.dedup();
    let sig = (me * 0.022).max(0.6);
    let mut boxes = vec![(w, h, 0usize, 0usize); 256];
    for y in 0..h {
        for x in 0..w {
            let b = &mut boxes[s.g[y * w + x] as usize];
            *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
        }
    }
    let lines_w = lw * 0.62;
    let mut inner: Vec<(Vec<(Vec2, f32)>, u32)> = vec![];
    for g in kinds.iter().copied().filter(|g| *g > 0) {
        let b = boxes[g as usize];
        let pad = 4 + (sig * 3.0) as usize;
        let (x0, y0) = (b.0.saturating_sub(pad), b.1.saturating_sub(pad));
        let (x1, y1) = ((b.2 + pad + 1).min(w), (b.3 + pad + 1).min(h));
        let (bw, bh) = (x1 - x0, y1 - y0);
        let id = |i: usize| (y0 + i / bw) * w + x0 + i % bw;
        let mine = Field::by(bw, bh, |i| f32::from(s.g[id(i)] == g));
        let mut l = Field::by(bw, bh, |i| lit.a[id(i)]);
        let iron = (0..bw * bh)
            .filter(|i| mine.a[*i] > 0.0 && s.hard[id(*i)])
            .count()
            * 2
            > mine.a.iter().filter(|v| **v > 0.0).count();
        soft(&mut l, &mine, if iron { sig * 0.45 } else { sig });
        for i in 0..bw * bh {
            if s.g[id(i)] == g {
                lit.a[id(i)] = l.a[i];
            }
        }
        // a line where this piece lies in front of another one, as strong as the step is deep
        let finger = (20..40).contains(&(g - 1));
        if g > EYES || (finger && metre < 170.0 * hp) {
            continue;
        }
        let mut f = mine;
        f.blur(0.8);
        let o = vec2(x0 as f32, y0 as f32);
        let deep = |p: Vec2, n: Vec2| -> f32 {
            let (a, b) = (s_at(&s, p - n * 1.6), s_at(&s, p + n * 1.6));
            match (a, b) {
                (Some(a), Some(b)) => smooth(0.03, 0.16, b - a),
                _ => 0.0,
            }
        };
        for (li, l) in f.trace(0.5).into_iter().enumerate() {
            if l.len() < 8 {
                continue;
            }
            let l: Vec<Vec2> = l.into_iter().map(|p| p + o).collect();
            let c = redraw(
                &l,
                true,
                eps * q * 0.8,
                shake * q,
                look.seed + u32::from(g) * 13 + li as u32,
            );
            let n = c.p.len();
            if n < 3 {
                continue;
            }
            // which way is out
            let hand = area(&l).signum();
            let wd: Vec<f32> = (0..n)
                .map(|i| {
                    let t = (c.p[(i + 1) % n] - c.p[(i + n - 1) % n]).normalize_or_zero();
                    deep(c.p[i], vec2(t.y, -t.x) * hand)
                })
                .collect();
            let Some(start) = (0..n).find(|i| wd[*i] < 0.05) else {
                continue;
            };
            let mut run: Vec<(Vec2, f32)> = vec![];
            for k in 1..=n {
                let i = (start + k) % n;
                if wd[i] > 0.05 && k < n {
                    run.push((c.p[i] / q, wd[i]));
                } else if !run.is_empty() {
                    let pts: Vec<Vec2> = run.iter().map(|r| r.0).collect();
                    if length(&pts) > metre * 0.06 {
                        let pr = pressed(&pts, lines_w, 0.2, 0.3, look.seed + k as u32);
                        inner.push((
                            pr.iter()
                                .zip(&run)
                                .map(|(a, r)| (a.0, a.1 * (0.45 + 0.75 * r.1)))
                                .collect(),
                            look.seed + k as u32,
                        ));
                    }
                    run.clear();
                }
            }
        }
    }
    // edges inside one piece: folds, knuckles, the rims of plates
    let pens = {
        let r = (l1 * 0.7).max(1.0) as usize;
        let mut e = Field::by(w, h, |i| {
            let (x, y) = (i % w, i / w);
            if s.g[i] == 0 || x < r || y < r || x + r >= w || y + r >= h || s.g[i] > EYES {
                return 0.0;
            }
            let mut v = smooth(0.42, 0.85, 1.0 - s.open[i]) * 0.9;
            for j in [i - r, i + r, i - r * w, i + r * w] {
                if s.g[j] == s.g[i] {
                    v = v.max(smooth(0.05, 0.14, s.z[j] - s.z[i]));
                    if s.hard[i] && s.hard[j] {
                        let d = s.n[i].normalize_or_zero().dot(s.n[j].normalize_or_zero());
                        v = v.max(smooth(0.18, 0.55, 1.0 - d) * 0.9);
                    }
                }
            }
            v
        });
        e.blur((l1 * 0.35).max(0.5));
        line(
            &e,
            0.42,
            (lw * lw * 9.0).max(metre * metre * 0.0006),
            eps * 0.55,
            9,
        )
    };
    let mut deepin = inside.clone();
    // paint stops short of the line
    deepin.blur((l1 * 0.9).max(0.7));

    let full = look.fill >= 0.995;
    // paint soaks upwards in tongues; the same tongue stays in the same place of the body
    let wet = Field::by(w, h, |i| {
        if full || look.flash {
            return 1.0;
        }
        let (x, y) = ((i % w) as f32 / me, (i / w) as f32 / me);
        let t = noise(x * 9.0, y * 1.6, 3) * 0.6 + noise(x * 21.0, y * 4.0, 4) * 0.25 - 0.4;
        (look.fill * 1.04 - s.hgt[i] + 0.085 * t) * 22.0 + 0.5
    });
    let wobble = |x: usize, y: usize, k: u32| {
        noise(
            x as f32 / (me * 0.16),
            y as f32 / (me * 0.16),
            look.seed ^ k,
        ) - 0.5
    };
    // everything lighter than `t`, painted or not yet painted
    let tone = |t: f32, painted: bool, inset: f32, k: u32| {
        let mut f = Field::by(w, h, |i| {
            if s.g[i] == 0 {
                return -1.0;
            }
            let l = lit.a[i] + 0.10 * wobble(i % w, i / w, k);
            let a = ((l - t) * 5.0 + 0.5).clamp(-1.0, 2.0);
            let wt = if painted { wet.a[i] } else { 1.0 - wet.a[i] };
            a.min(wt.clamp(-1.0, 2.0))
                .min((deepin.a[i] - inset) * 4.0 + 0.5)
        });
        f.blur((me * 0.006).max(0.5));
        f
    };

    let mut o = Canvas::new(sw, sh);
    let seed = look.seed;
    if look.ghost {
        // as if the sheet had been exposed for a moment only
        o.fill(&shape, 0.42, |_, _| {
            if look.fill > 0.9 {
                pot.shade
            } else {
                mix(INK, pot.shade, 0.35)
            }
        });
        return Some(Cel {
            sheet: o,
            at,
            metre,
        });
    }
    // cut free: a breath of haze round the whole figure
    let free: Vec<_> = outline
        .iter()
        .map(|c| {
            let mut p: Vec<(Vec2, f32)> = c.p.iter().map(|p| (*p, lw * 2.0)).collect();
            p.push(p[0]);
            (p, Brush::wet(seed))
        })
        .collect();
    let halo = Mask::strokes(&free, sw, sh);
    o.lay(&halo, 0.5, |_, _| HAZE);

    let ink = if look.flash {
        mix(pot.light, [1.0; 3], 0.25)
    } else {
        INK
    };
    let up_dir = vec2(0.25, -0.97);
    o.fill(&shape, 1.0, |x, y| {
        // ink is not one black either
        let n = noise(x / (lw * 9.0), y / (lw * 9.0), 7);
        mix(
            ink,
            if look.flash { pot.base } else { rgb(0x1a1722) },
            n * 0.35,
        )
    });
    let paint = |o: &mut Canvas, c: &[Curve], by: Vec2, col: Rgb, a: f32, s: f32| {
        let l: Vec<Vec<Vec2>> = c.iter().map(|c| c.moved(by)).collect();
        o.fill(&l, a, |x, y| gouache(col, x, y, up_dir, s, 11));
    };
    let mark = lw * 1.5;
    if look.flash {
        // the shade side as black patches: the pose has to read in one picture
        let f = tone(0.12, true, 0.9, 3);
        let f = Field::by(w, h, |i| {
            if s.g[i] == 0 {
                -1.0
            } else {
                (1.0 - f.a[i]).min((deepin.a[i] - 0.86) * 4.0 + 0.5)
            }
        });
        let l = line(&f, 0.5, small * 2.0, eps, 8);
        paint(&mut o, &l, Vec2::ZERO, INK, 1.0, mark);
    } else {
        if !full {
            // still dark: a plane or two towards the light, and a thin rim
            paint(
                &mut o,
                &line(&tone(0.44, false, 0.75, 1), 0.5, small, eps * 0.9, 2),
                Vec2::ZERO,
                pot.plane,
                1.0,
                mark,
            );
            paint(
                &mut o,
                &line(&tone(0.80, false, 0.75, 2), 0.5, small, eps * 0.9, 3),
                Vec2::ZERO,
                mix(pot.plane, pot.line, 0.22),
                1.0,
                mark,
            );
        }
        if look.fill > 0.01 {
            // the register is a little off, away from the shade side
            let by = vec2(-0.35, -0.3) * lw;
            let heat = look.over * 0.16;
            let a = line(
                &tone(-0.16 - heat * 1.6, true, 0.78, 3),
                0.5,
                small,
                eps * 0.9,
                4,
            );
            let b = line(&tone(0.24 - heat, true, 0.80, 4), 0.5, small, eps * 0.9, 5);
            let c = line(
                &tone(0.76 - heat, true, 0.86, 5),
                0.5,
                small * 0.6,
                eps * 0.8,
                6,
            );
            paint(&mut o, &a, by, pot.shade, 1.0, mark);
            paint(&mut o, &b, by, pot.base, 1.0, mark);
            paint(&mut o, &c, by, pot.light, 1.0, mark);
            // where the shade begins the brush pulls a few ticks over into the light
            if metre > 110.0 * hp {
                let mut ticks = vec![];
                for (ci, c) in b.iter().enumerate() {
                    let hand = area(&c.p).signum();
                    let mut gone = 0.0;
                    let every = lw * 3.1;
                    for i in 0..c.p.len() {
                        let (p0, p1) = (c.p[i], c.p[(i + 1) % c.p.len()]);
                        let d = p1 - p0;
                        let l = d.length();
                        let mut t = every - gone;
                        while t < l {
                            let at = p0 + d * (t / l);
                            let r = seed.wrapping_mul(5) + ci as u32 * 977 + (at.x * 3.0) as u32;
                            let n = vec2(-d.y, d.x) / l * hand;
                            // only at the shade side, and not at the outline
                            if noise(at.x / (lw * 14.0), at.y / (lw * 14.0), 21) > 0.47
                                && n.dot(vec2(-0.55, -0.8)) > 0.45
                                && deepin.at((at - n * lw * 3.0) * q) > 0.97
                            {
                                let len = lw * (2.0 + 9.0 * hash(r) * hash(r + 4));
                                let e = at + (n * 0.75 + vec2(-0.3, -0.5) * 0.5) * len;
                                ticks.push((
                                    vec![
                                        (at - n * lw * 1.2, lw * 0.55),
                                        (at.lerp(e, 0.5), lw * 0.42),
                                        (e, lw * 0.05),
                                    ],
                                    Brush::wet(r),
                                ));
                            }
                            t += every * (0.7 + 0.6 * hash(r + 9));
                        }
                        gone = (gone + l) % every;
                    }
                }
                let k = Mask::strokes(&ticks, sw, sh);
                o.lay(&k, 1.0, |x, y| gouache(pot.shade, x, y, up_dir, mark, 11));
            }
            if !full {
                // the edge of the wet paint is the brightest
                let f = Field::by(w, h, |i| {
                    let band = 0.5 - ((wet.a[i] - 1.1).abs() - 0.5 - 1.2 * look.gulp);
                    if s.g[i] == 0 {
                        -1.0
                    } else {
                        band.clamp(-1.0, 1.0).min((deepin.a[i] - 0.8) * 4.0 + 0.5)
                    }
                });
                paint(
                    &mut o,
                    &line(&f, 0.5, small * 0.5, eps * 0.7, 7),
                    by,
                    pot.light,
                    1.0,
                    mark,
                );
            }
        }
    }
    // lines inside: ink over paint, a coloured pencil on the black
    let dark: Vec<_> = inner
        .iter()
        .map(|(p, s)| (p.clone(), Brush::dry(*s, 0.0, 0.25)))
        .collect();
    let k = Mask::strokes(&dark, sw, sh);
    let line_col = |x: f32, y: f32| {
        let i = ((y * q) as usize).min(h - 1) * w + ((x * q) as usize).min(w - 1);
        if look.flash || wet.a[i] > 0.5 {
            INK
        } else {
            pot.line
        }
    };
    o.lay(&k, 1.0, line_col);

    let l: Vec<&[Vec2]> = pens.iter().map(|c| &c.p[..]).collect();
    let k = Mask::poly(&l, sw, sh);
    o.lay(&k, 1.0, |x, y| {
        let c = line_col(x, y);
        if c == INK { c } else { mix(INK, c, 0.42) }
    });

    if !look.flash && !full {
        // rim: a thin dry line along the lit side, broken
        let mut rim = vec![];
        for c in &outline {
            let hand = area(&c.p).signum();
            for (i, st) in c.strokes(metre * 0.5).iter().enumerate() {
                let sd = seed + i as u32 * 7;
                let mut run: Vec<Vec2> = vec![];
                let mut put = |run: &mut Vec<Vec2>| {
                    if length(run) > metre * 0.07 {
                        rim.push((
                            pressed(run, lw * 0.62, 0.25, 0.45, sd),
                            Brush::dry(sd, 0.12, 0.4),
                        ));
                    }
                    run.clear();
                };
                for k in 0..st.len() {
                    let d = (st[(k + 1).min(st.len() - 1)] - st[k.saturating_sub(1)])
                        .normalize_or_zero();
                    let n = vec2(d.y, -d.x) * hand;
                    let p = st[k] - n * lw * 1.35;
                    let cell = wet.cell(p * q);
                    if n.dot(vec2(-0.62, -0.78)) > 0.12 && wet.a[cell] < 0.5 && s.g[cell] > 0 {
                        run.push(p);
                    } else {
                        put(&mut run);
                    }
                }
                put(&mut run);
            }
        }
        let k = Mask::strokes(&rim, sw, sh);
        o.lay(&k, 1.0, |_, _| pot.line);
    }

    // the outline itself, stroke by stroke: heavier below and behind, past the corners, sometimes dry
    let mut out = vec![];
    for c in &outline {
        let hand = area(&c.p).signum();
        for (i, st) in c.strokes(metre * 0.75).iter().enumerate() {
            let sd = seed.wrapping_mul(3) + i as u32 * 17;
            if length(st) < lw * 2.0 {
                continue;
            }
            let mut st = st.clone();
            let n = st.len();
            // through the corner and beyond
            let go = |a: Vec2, b: Vec2, k: f32| b + (b - a).normalize_or_zero() * lw * k;
            let (e0, e1) = (
                go(st[1], st[0], 0.6 + 1.6 * hash(sd)),
                go(st[n - 2], st[n - 1], 0.6 + 2.2 * hash(sd + 1)),
            );
            st.insert(0, e0);
            st.push(e1);
            let pr = pressed(&st, lw, 0.10, 0.22, sd);
            let pr = pr
                .iter()
                .enumerate()
                .map(|(k, (p, wd))| {
                    let d = (st[(k + 1).min(st.len() - 1)] - st[k.saturating_sub(1)])
                        .normalize_or_zero();
                    let nn = vec2(d.y, -d.x) * hand;
                    let shade = 0.5 + 0.5 * nn.dot(vec2(0.5, 0.86));
                    (*p, wd * (0.38 + 0.95 * shade))
                })
                .collect();
            let dry = if hash(sd + 3) > 0.75 { 0.45 } else { 0.08 };
            out.push((pr, Brush::dry(sd, 0.0, dry)));
        }
    }
    let k = Mask::strokes(&out, sw, sh);
    o.lay(&k, 1.0, |_, _| INK);

    // eyes and mark: always there, in a frame of ink
    let feature = |id: u8, r: f32| {
        let mut f = Field::by(w, h, |i| f32::from(s.g[i] == id + 1));
        f.blur(r.max(0.55));
        f
    };
    for (id, col) in [(MARK, pot.base), (EYES, mix(pot.light, [1.0; 3], 0.35))] {
        let f = feature(id, me * 0.004);
        let iso = if metre < 130.0 * hp { 0.25 } else { 0.4 };
        let c = line(&f, iso, 0.8, eps * 0.5, 20 + u32::from(id));
        let mut frame = vec![];
        for c in &c {
            let mut p: Vec<(Vec2, f32)> =
                c.p.iter()
                    .map(|p| (*p, if id == EYES { lw * 2.2 } else { lw * 1.1 }))
                    .collect();
            p.push(p[0]);
            frame.push((p, Brush::wet(seed)));
        }
        let k = Mask::strokes(&frame, sw, sh);
        o.lay(&k, 1.0, |_, _| INK);
        let l: Vec<&[Vec2]> = c.iter().map(|c| &c.p[..]).collect();
        let col = if look.flash { INK } else { col };
        o.fill(&l, 1.0, |_, _| col);
    }
    Some(Cel {
        sheet: o,
        at,
        metre,
    })
}

fn s_at(s: &Sight, p: Vec2) -> Option<f32> {
    let (x, y) = (p.x as i32, p.y as i32);
    if x < 0 || y < 0 || x >= s.w as i32 || y >= s.h as i32 {
        return None;
    }
    let i = y as usize * s.w + x as usize;
    (s.g[i] > 0).then_some(s.z[i])
}
