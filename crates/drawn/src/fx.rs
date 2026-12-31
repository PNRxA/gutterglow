//! Everything that is drawn and is not a fighter: swooshes, stars, splashes, smoke, bolts, flames, rain.
//! Shapes are held on twos by their own age; their place follows the camera.
use crate::brush::{Brush, Canvas, Mask, Rgb, gouache, mix, noise, pressed, rgb, smooth};
use crate::figure::{INK, POTS, View};
use crate::film::{FPS, Mood};
use crate::geom::{Field, area, length, redraw};
use gutterglow_stage::ease::{hash, lerp};
use gutterglow_stage::fight::{EDGE, Kind, PLATFORMS};
use gutterglow_stage::show::{Cast, Frame, HitNow, Ribbon};
use gutterglow_stage::{Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

/// The free light: a colour nobody has.
pub const MOTE: [Rgb; 3] = [rgb(0xe8b64a), rgb(0xfff0a8), rgb(0xfffdf0)];
const SMOKE: [Rgb; 2] = [rgb(0xcabda9), rgb(0x85767a)];

type Stroke = (Vec<(Vec2, f32)>, Brush);

/// Blows that get an impact picture.
fn heavy(h: &HitNow) -> bool {
    matches!(h.hit.kind, Kind::Clash | Kind::Smash) || h.hit.power >= 0.8 && !h.hit.blocked
}

pub fn mood(f: &Frame, calm: bool) -> Mood {
    let mut m = Mood::default();
    for h in &f.hits {
        let n = (h.age * FPS) as u32;
        if heavy(h) {
            m.impact |= n < 1 && !calm;
            let k = 1.0 - smooth(h.hit.stop * 0.6, h.hit.stop + 0.25, h.age);
            m.dark = m.dark.max(k * 0.75 * h.hit.power);
            if k > 0.0 {
                m.tint = POTS[f.fighters[h.hit.attacker].who].base;
                m.light = m.light.max(k * 0.5);
            }
        }
    }
    if let Some((_, a)) = f.blast {
        m.impact |= a * FPS < 1.0 && !calm;
        let k = 1.0 - smooth(0.25, 1.1, a);
        m.dark = m.dark.max(k * 0.6);
        m.tint = POTS[f.fighters[0].who].base;
        m.light = m.light.max(k * 0.8);
    }
    for b in &f.fighters {
        let c = if b.change > 0.0 && b.change < 1.0 {
            smooth(0.0, 0.12, b.change)
        } else {
            0.0
        };
        let c = c.max(b.charge.sqrt());
        if c > 0.0 {
            m.dark = m.dark.max(c * 0.85);
            m.tint = POTS[b.who].base;
            m.light = m.light.max(c * 0.45);
        }
        // whoever is too full keeps the street dark between the two
        m.dark = m
            .dark
            .max(((b.fill - 1.0) / 0.3).clamp(0.0, 1.0).sqrt() * 0.75);
        let g = b.gulp * 0.12;
        if g > m.light {
            m.light = g;
            m.tint = POTS[b.who].base;
        }
    }
    m
}

fn dir(a: f32) -> Vec2 {
    vec2(a.cos(), a.sin())
}
fn size(c: &Canvas) -> Vec2 {
    vec2(c.w as f32, c.h as f32)
}

/// A star as a hand cuts it: uneven rays, sides a little hollow. `along`: longer that way.
fn star(at: Vec2, r: f32, rays: usize, deep: f32, along: Vec2, seed: u32) -> Vec<Vec2> {
    let n = rays * 2;
    let turn = hash(seed) * TAU;
    let mut p = vec![];
    for i in 0..n {
        let k = seed.wrapping_mul(53) + i as u32;
        let a = turn + (i as f32 + 0.7 * (hash(k) - 0.5)) / n as f32 * TAU;
        let tip = i % 2 == 0;
        let mut q = if tip {
            0.62 + 0.55 * hash(k + 99)
        } else {
            deep * (0.75 + 0.5 * hash(k + 7))
        };
        let d = dir(a);
        if tip {
            q *= 1.0 + 0.9 * d.dot(along).max(0.0).powi(3) + 0.3 * d.dot(-along).max(0.0).powi(3);
        }
        p.push(at + d * r * q);
    }
    // hollow sides
    let mut out = vec![];
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        out.push(a);
        out.push((a + b) * 0.5 + (at - (a + b) * 0.5) * 0.10);
    }
    out
}

/// A splash: round blobs with necks and tails.
fn drop_shape(at: Vec2, v: Vec2, r: f32, seed: u32) -> Vec<Vec2> {
    let l = v.length();
    let d = v.normalize_or(vec2(0.0, 1.0));
    let n = vec2(-d.y, d.x);
    let bend = (hash(seed) - 0.5) * 0.5;
    let mut p = vec![];
    for i in 0..=8 {
        let a = (i as f32 / 8.0 - 0.5) * std::f32::consts::PI * 1.25;
        p.push(at + (d * a.cos() + n * a.sin()) * r * (0.9 + 0.25 * hash(seed + i)));
    }
    let tail = at - d * (r + l) + n * bend * l;
    p.push(at - d * (r * 0.8 + l * 0.35) + n * (r * 0.35 + bend * l * 0.3));
    p.push(tail);
    p.push(at - d * (r * 0.8 + l * 0.35) - n * (r * 0.35 - bend * l * 0.3));
    let c = redraw(&p, true, r * 0.07, 0.0, seed).p;
    if c.len() > 2 { c } else { p }
}

/// Ink round shapes, then their colour, a little beside it.
fn inked(c: &mut Canvas, s: &[Vec<Vec2>], w: f32, col: Rgb, seed: u32) {
    let k: Vec<_> = s
        .iter()
        .map(|s| {
            let mut p: Vec<(Vec2, f32)> = s
                .iter()
                .enumerate()
                .map(|(i, p)| (*p, w * (0.6 + 0.8 * hash(seed + i as u32))))
                .collect();
            p.push(p[0]);
            (p, Brush::wet(seed))
        })
        .collect();
    let m = Mask::strokes(&k, c.w, c.h);
    c.lay(&m, 1.0, |_, _| INK);
    c.fill(s, 1.0, |x, y| {
        gouache(col, x, y, vec2(0.3, -0.95), w * 2.0, 5)
    });
}

/// Puffs of smoke: (place, radius, age 0..1). They grow holes and end as curls.
fn smoke(c: &mut Canvas, puffs: &[(Vec2, f32, f32)], col: [Rgb; 2], lw: f32, seed: u32) {
    let (mut lo, mut hi) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
    for (p, r, _) in puffs {
        lo = lo.min(*p - *r * 1.2);
        hi = hi.max(*p + *r * 1.2);
    }
    lo = lo.max(vec2(-60.0, -60.0));
    hi = hi.min(size(c) + 60.0);
    if puffs.is_empty() || hi.x - lo.x < 3.0 || hi.y - lo.y < 3.0 {
        return;
    }
    let q = (260.0 / (hi - lo).max_element()).min(0.6);
    let (w, h) = (
        ((hi.x - lo.x) * q) as usize + 2,
        ((hi.y - lo.y) * q) as usize + 2,
    );
    // a puff is never one ball: two smaller ones sit on it
    let puffs: Vec<(Vec2, f32, f32)> = puffs
        .iter()
        .enumerate()
        .flat_map(|(i, (p, r, a))| {
            let h = |k: u32| hash(seed + i as u32 * 9 + k);
            let o = |k: u32, s: f32| {
                *p + dir(-h(k) * 2.8 - 0.2 + if k == 2 { 0.9 } else { 0.0 }) * *r * s
            };
            [
                (*p, r * 0.82, *a),
                (o(1, 0.62), r * 0.56, (a + 0.08).min(1.0)),
                (o(2, 0.72), r * 0.44, (a + 0.14).min(1.0)),
            ]
        })
        .collect();
    let field = |shift: Vec2, grow: f32| {
        let mut f = Field::new(w, h, -1.0);
        for (i, a) in f.a.iter_mut().enumerate() {
            let p = lo + vec2((i % w) as f32 + 0.5, (i / w) as f32 + 0.5) / q;
            let mut v = -1.0f32;
            for (k, (o, r, age)) in puffs.iter().enumerate() {
                let r = r * grow;
                let e = p - *o - shift * r;
                let l = e.length() / r;
                if l > 1.3 {
                    continue;
                }
                // lumps round the rim
                let an = e.y.atan2(e.x);
                let lump = 0.17 * (an * 2.5 + hash(k as u32 + seed) * 9.0).sin().abs();
                let mut u = 1.0 - l + lump;
                // the hole comes from below and behind
                let hole = smooth(0.25, 1.0, *age) * 1.15;
                if hole > 0.0 {
                    let from = dir(hash(k as u32 * 3 + seed) * 2.2 + 0.5) * r * (0.95 - 0.55 * age);
                    u = u.min((e - from).length() / r - hole);
                }
                v = v.max(u);
            }
            *a = v * 4.0;
        }
        f
    };
    let draw = |f: &Field| {
        f.trace(0.0)
            .into_iter()
            .map(|l| l.into_iter().map(|p| lo + p / q).collect::<Vec<_>>())
            .filter(|l| area(l).abs() > lw * lw * 12.0)
            .map(|l| redraw(&l, true, lw * 0.55, lw * 0.2, seed))
            .filter(|c| c.p.len() > 2)
            .collect::<Vec<_>>()
    };
    let out = draw(&field(Vec2::ZERO, 1.0));
    let l: Vec<&[Vec2]> = out.iter().map(|c| &c.p[..]).collect();
    c.fill(&l, 1.0, |x, y| {
        gouache(col[1], x, y, vec2(0.8, 0.6), lw * 9.0, 3)
    });
    let lit = draw(&{
        let (a, mut b) = (field(Vec2::ZERO, 0.93), field(vec2(-0.20, -0.24), 0.95));
        b.a.iter_mut().zip(&a.a).for_each(|(b, a)| *b = b.min(*a));
        b
    });
    let l: Vec<&[Vec2]> = lit.iter().map(|c| &c.p[..]).collect();
    c.fill(&l, 1.0, |x, y| {
        gouache(col[0], x, y, vec2(0.8, 0.6), lw * 9.0, 4)
    });
    let mut s = vec![];
    for (i, k) in out.iter().enumerate() {
        for (j, st) in k.strokes(lw * 45.0).iter().enumerate() {
            let sd = seed + (i * 31 + j) as u32;
            if length(st) > lw * 4.0 && hash(sd) > 0.12 {
                s.push((
                    pressed(st, lw * 0.95, 0.2, 0.4, sd),
                    Brush::dry(sd, 0.05, 0.45),
                ));
            }
        }
    }
    let m = Mask::strokes(&s, c.w, c.h);
    c.lay(&m, 1.0, |_, _| INK);
}

/// A bolt as it is drawn: straight pieces, sharp turns, thick to thin.
fn bolt(c: &mut Canvas, a: Vec2, b: Vec2, amp: f32, w: f32, col: Rgb, seed: u32) {
    let mut p = vec![a, b];
    let mut s = seed;
    let mut am = amp;
    for _ in 0..3 {
        let mut q = vec![p[0]];
        for k in p.windows(2) {
            s = s.wrapping_add(17);
            let n = (k[1] - k[0]).perp().normalize_or_zero();
            q.push(k[0].lerp(k[1], 0.35 + 0.3 * hash(s)) + n * (hash(s + 5) - 0.5) * 2.0 * am);
            q.push(k[1]);
        }
        p = q;
        am *= 0.55;
    }
    let line = |k: f32| -> Vec<(Vec2, f32)> {
        let n = p.len() as f32;
        p.iter()
            .enumerate()
            .map(|(i, p)| {
                (
                    *p,
                    w * k
                        * if i == 0 { 0.35 } else { 1.0 }
                        * (1.0 - i as f32 / n * 0.85)
                        * (0.6 + 0.7 * hash(seed + i as u32)),
                )
            })
            .collect()
    };
    c.stroke(&line(2.3), Brush::wet(seed), 1.0, INK);
    c.stroke(&line(1.35), Brush::wet(seed), 1.0, col);
    c.stroke(&line(0.6), Brush::wet(seed), 1.0, mix(col, [1.0; 3], 0.8));
}

/// The way of a weapon as brush marks along it.
fn swoosh(c: &mut Canvas, v: &View, r: &Ribbon, who: usize, lw: f32, tick: u32) {
    let pot = POTS[who];
    let pt: Vec<(Vec2, Vec2, f32)> = r
        .points
        .iter()
        .step_by(4)
        .map(|p| (v.px(p.0), v.px(p.1), p.2 / 0.16))
        .collect();
    if pt.len() < 3 {
        return;
    }
    // cut the corners twice: the hand swings, it does not go from point to point
    let mut pt = pt;
    for _ in 0..2 {
        let mut q = vec![pt[0]];
        for w in pt.windows(2) {
            let at = |t: f32| {
                (
                    w[0].0.lerp(w[1].0, t),
                    w[0].1.lerp(w[1].1, t),
                    lerp(w[0].2, w[1].2, t),
                )
            };
            q.push(at(0.25));
            q.push(at(0.75));
        }
        q.push(pt[pt.len() - 1]);
        pt = q;
    }
    let young = pt[pt.len() - 1].2;
    let seed = tick / 2 * 7 + who as u32;
    // the solid shape: broad at the weapon, gone at its tail
    if young < 0.45 {
        let far = 0.72;
        let on: Vec<_> = pt.iter().filter(|p| p.2 < far).collect();
        if on.len() > 2 {
            let mut l: Vec<Vec2> = on.iter().map(|p| p.1).collect();
            let k = |p: &(Vec2, Vec2, f32)| {
                (1.0 - (p.2 - young) / (far - young))
                    .clamp(0.0, 1.0)
                    .powf(0.8)
            };
            l.extend(on.iter().rev().map(|p| {
                let j = 0.10 * (noise(p.2 * 26.0, 0.0, seed) - 0.5);
                p.1.lerp(p.0, (0.80 * k(p) + j).max(0.0))
            }));
            c.fill(&[&l], 1.0, |x, y| {
                gouache(pot.shade, x, y, vec2(1.0, 0.0), lw * 2.0, 8)
            });
            let mut l: Vec<Vec2> = on.iter().map(|p| p.1.lerp(p.0, 0.06 * k(p))).collect();
            l.extend(
                on.iter()
                    .rev()
                    .map(|p| p.1.lerp(p.0, 0.50 * k(p).powf(1.5))),
            );
            c.fill(&[&l], 1.0, |x, y| {
                gouache(pot.base, x, y, vec2(1.0, 0.0), lw * 2.0, 9)
            });
        }
    }
    let mut s: [Vec<Stroke>; 3] = [vec![], vec![], vec![]];
    for k in 0..11u32 {
        let h = |i: u32| hash(seed * 11 + k * 5 + i);
        let across = (k as f32 + h(0)) / 11.0;
        let (from, to) = (0.55 + 0.45 * h(1), young + 0.35 * h(2) * young);
        let l: Vec<Vec2> = pt
            .iter()
            .filter(|p| p.2 <= from && p.2 >= to)
            .map(|p| p.1.lerp(p.0, across * 0.9))
            .collect();
        if l.len() < 3 {
            continue;
        }
        let w = lw * (0.8 + 2.6 * h(3)) * (1.0 - 0.6 * young);
        let which = if k == 0 {
            0
        } else if h(4) > 0.62 {
            1
        } else if h(4) > 0.3 {
            2
        } else {
            0
        };
        s[which].push((
            pressed(&l, w, 0.55, 0.12, seed + k),
            Brush::dry(seed + k, 0.18 + 0.4 * young, 0.0),
        ));
    }
    let edge: Vec<Vec2> = pt.iter().filter(|p| p.2 < 0.8).map(|p| p.1).collect();
    if edge.len() > 2 {
        s[0].push((
            pressed(&edge, lw * 1.7, 0.7, 0.08, seed),
            Brush::dry(seed, 0.1 + 0.3 * young, 0.0),
        ));
    }
    for (s, col) in s.iter().zip([INK, pot.light, pot.base]) {
        let m = Mask::strokes(s, c.w, c.h);
        c.lay(&m, 1.0, |_, _| col);
    }
}

/// Rays from the border towards a point, as wedges of ink.
#[allow(clippy::too_many_arguments)]
fn focus(c: &mut Canvas, at: Vec2, hole: f32, n: u32, wide: f32, col: Rgb, a: f32, seed: u32) {
    let far = size(c).length();
    let l: Vec<Vec<Vec2>> = (0..n)
        .map(|i| {
            let h = |k: u32| hash(seed * 91 + i * 4 + k);
            let an = (i as f32 + h(0)) / n as f32 * TAU;
            let r = hole * (0.8 + 1.1 * h(1));
            let w = wide * (0.25 + 1.2 * h(2) * h(2));
            let d = dir(an);
            vec![at + d * r, at + dir(an + w) * far, at + dir(an - w) * far]
        })
        .collect();
    // one by one: they lie over each other
    for l in l {
        c.fill(&[l], a, |_, _| col);
    }
}

/// Flames behind somebody full to the brim: tongues that lick upwards, black inside so that the figure stands free.
fn flames(c: &mut Canvas, at: Vec2, r: f32, k: f32, who: usize, lw: f32, seed: u32) {
    let ring = |r0: f32, h: f32, thin: f32, sd: u32| -> Vec<Vec<Vec2>> {
        let n = 15;
        // the black between them is a blot, not a disc
        let blot = |i: u32| {
            let d = dir(i as f32 / 24.0 * TAU);
            at + d
                * vec2(r0 * 0.84, r0 * 0.94)
                * (0.72 + 0.34 * noise(d.x * 2.2 + 9.0, d.y * 2.2 + 9.0, sd) + 0.10 * hash(sd + i))
        };
        let mut l = vec![];
        if thin > 1.2 || thin == 0.8 {
            l.push((0..24).map(blot).collect::<Vec<_>>());
        }
        for i in 0..n {
            let q = |j: u32| hash(sd * 31 + i * 5 + j);
            // more of them above than below
            let a = (i as f32 + 0.8 * (q(0) - 0.5)) / n as f32 * TAU;
            let d = dir(a);
            let root = at + d * vec2(r0 * 0.80, r0 * 0.94);
            let len = h * (0.45 + 0.95 * q(1)) * (0.60 + 0.90 * (-d.y).max(-0.5));
            let way = (d * 0.55 + vec2(0.0, -1.0)).normalize();
            let side = vec2(-way.y, way.x);
            let bend = (q(2) - 0.5) * 1.1 + d.x * 0.35;
            let w = r0 * (0.20 + 0.10 * q(3)) * thin;
            let mid = |t: f32| {
                root + way * len * t + side * len * bend * (t * (1.0 - t) * 1.6 - 0.25 * t * t)
            };
            let wd = |t: f32| w * (1.0 - t).powf(0.75) * (1.0 + 0.5 * (t * 7.0).sin() * (1.0 - t));
            let mut p: Vec<Vec2> = (0..=10)
                .map(|j| j as f32 / 10.0)
                .map(|t| mid(t) + side * wd(t))
                .collect();
            p.extend(
                (0..10)
                    .rev()
                    .map(|j| j as f32 / 10.0)
                    .map(|t| mid(t) - side * wd(t)),
            );
            l.push(p);
            // a bit that has torn off
            if q(4) > 0.6 {
                let o = mid(1.0) + way * len * 0.25;
                l.push(drop_shape(o, -way * w * 1.6, w * 0.28, sd + i));
            }
        }
        l
    };
    let pot = POTS[who];
    let one = |c: &mut Canvas, l: &[Vec<Vec2>], col: Rgb| {
        for p in l {
            c.fill(&[p], 1.0, |x, y| {
                gouache(col, x, y, vec2(0.0, 1.0), lw * 3.0, 6)
            });
        }
    };
    one(c, &ring(r, r * 1.35 * k, 1.35, seed), INK);
    one(c, &ring(r * 0.97, r * 1.28 * k, 1.0, seed), pot.shade);
    one(
        c,
        &ring(r * 0.93, r * 0.95 * k, 0.62, seed),
        mix(pot.base, pot.shade, 0.25),
    );
    one(c, &ring(r * 0.90, r * 0.75 * k, 0.8, seed + 9), INK);
}

fn floor_at(p: Vec3) -> Option<f32> {
    if let Some(q) = PLATFORMS
        .iter()
        .find(|q| (p.x - q.0).abs() < q.2 && p.y > q.1 - 0.1)
    {
        return Some(q.1);
    }
    (p.x.abs() < EDGE && p.y > -0.2).then_some(0.0)
}

fn weight(c: &Canvas) -> f32 {
    c.h as f32 / 720.0 * 2.2
}

/// Behind the fighters.
pub fn back(cast: &Cast, f: &Frame, v: &View, tick: u32, mood: &Mood) -> Canvas {
    let mut c = Canvas::new(v.size.x as usize, v.size.y as usize);
    let lw = weight(&c);
    let two = tick / 2;
    if mood.impact {
        // the whole picture is one drawing: ink, and rays out of the blow
        let (at, who, col) = impact(f, v);
        c.px.fill([INK[0], INK[1], INK[2], 1.0]);
        let p = POTS[who];
        let m = v.metre(Vec3::ZERO);
        focus(
            &mut c,
            at,
            m * 0.8,
            46,
            0.10,
            mix(INK, p.shade, 0.55),
            1.0,
            tick,
        );
        focus(&mut c, at, m * 1.7, 30, 0.026, col, 1.0, tick + 3);
        c.fill(
            &[star(at, m * 2.0, 15, 0.5, Vec2::ZERO, tick)],
            1.0,
            |_, _| INK,
        );
        c.fill(
            &[star(at, m * 1.75, 13, 0.42, Vec2::ZERO, tick + 1)],
            1.0,
            |x, y| gouache(p.base, x, y, vec2(1.0, 0.0), lw * 3.0, 2),
        );
        c.fill(
            &[star(at, m * 1.15, 11, 0.45, Vec2::ZERO, tick + 2)],
            1.0,
            |_, _| mix(p.light, [0.93; 3], 0.4),
        );
        return c;
    }
    // where they stand: a few flat strokes of shade, and paint light on the slab
    for b in f.fighters.iter().filter(|b| !b.gone) {
        if let Some(y) = floor_at(b.root) {
            let up = (b.root.y - y).max(0.0);
            let k = 1.0 - smooth(0.0, 3.5, up);
            let w = if b.who == 1 { 1.05 } else { 0.75 } * (0.6 + 0.4 * k);
            for i in 0..3 {
                let z = 0.32 - 0.3 * i as f32;
                let e = w * (1.0 - 0.2 * (i as f32 - 1.0).abs());
                let x = b.root.x + 0.06 * (hash(two + i) - 0.5);
                let p: Vec<Vec2> = (0..=6)
                    .map(|j| v.px(vec3(x + e * (j as f32 / 3.0 - 1.0), y, z)))
                    .collect();
                let r = v.metre(b.root) * 0.045 + lw * 0.6;
                c.stroke(
                    &pressed(&p, r, 0.2, 0.3, i),
                    Brush::dry(i + two % 3, 0.1, 0.5),
                    0.75 * k,
                    INK,
                );
            }
            let glow = b.fill.min(1.0) * k;
            if glow > 0.15 {
                let p: Vec<Vec2> = (0..=6)
                    .map(|j| {
                        v.px(vec3(
                            b.root.x + w * 1.25 * (j as f32 / 3.0 - 1.0) * glow,
                            y,
                            0.75,
                        ))
                    })
                    .collect();
                c.stroke(
                    &pressed(&p, lw * 1.4, 0.3, 0.4, 3),
                    Brush::dry(two % 3 + 9, 0.32, 0.4),
                    0.55 * glow,
                    POTS[b.who].base,
                );
            }
        }
    }
    for b in f.fighters.iter().filter(|b| !b.gone) {
        let chest = b
            .world
            .transform_point3(b.bones[model_bone(cast, b.who, "spine")].translation.into());
        let at = v.px(chest);
        let m = v.metre(b.root);
        let change = if b.change > 0.0 && b.change < 1.0 {
            1.0
        } else {
            0.0f32
        };
        let over = ((b.fill - 1.0) / 0.3).clamp(0.0, 1.0);
        let k = (change * smooth(0.0, 0.2, b.change))
            .max(b.charge)
            .max(over * 0.8);
        if change.max(b.charge) > 0.02 {
            focus(&mut c, at, m * lerp(3.2, 2.0, k), 38, 0.045, INK, 0.92, two);
            focus(
                &mut c,
                at,
                m * lerp(3.6, 2.4, k),
                16,
                0.018,
                POTS[b.who].shade,
                0.9,
                two + 50,
            );
        }
        if k > 0.05 {
            let pulse = if change > 0.0 {
                1.0 + 0.8 * (1.0 - smooth(0.0, 0.35, b.change))
            } else {
                1.0
            };
            flames(
                &mut c,
                at,
                m * 0.92 * pulse,
                k * (0.55 + 0.5 * b.charge) + 0.15,
                b.who,
                lw,
                two * 3,
            );
        }
        // flung: lines in the air behind
        let v2 = v.px(b.root + b.vel * 0.02) - v.px(b.root);
        let sp = b.vel.length();
        let flung = f
            .hits
            .iter()
            .any(|h| f.fighters[h.hit.victim].who == b.who && !h.hit.blocked && h.hit.power > 0.7);
        if flung && sp > 11.0 && f.speed > 0.3 {
            // paint that cannot keep up
            let d = v2.normalize_or_zero();
            let n = vec2(-d.y, d.x);
            let l = m * (1.1 + 0.12 * sp).min(4.6);
            for (i, (w, k, col)) in [
                (0.62, 1.0, INK),
                (0.50, 0.94, POTS[b.who].shade),
                (0.30, 0.8, POTS[b.who].base),
                (0.10, 0.6, POTS[b.who].light),
            ]
            .into_iter()
            .enumerate()
            {
                let j = |i: u32| (hash(two * 7 + i) - 0.5) * m * 0.22;
                let p = [
                    at,
                    at - d * l * 0.3 * k + n * j(1),
                    at - d * l * 0.7 * k + n * j(2),
                    at - d * l * k + n * j(3),
                ];
                let w = [w * 0.25, w * 0.8, w * 0.5, 0.02].map(|w| w * m * 0.8);
                let st: Vec<(Vec2, f32)> = p.into_iter().zip(w).collect();
                c.stroke(&st, Brush::dry(two + i as u32, 0.0, 0.55), 1.0, col);
            }
        }
        if sp > 9.0 && f.speed > 0.3 {
            let d = v2.normalize_or_zero();
            let n = vec2(-d.y, d.x);
            for i in 0..9u32 {
                let h = |k: u32| hash(two * 17 + i * 3 + k + b.who as u32);
                let o = at + n * m * (h(0) - 0.5) * 2.0 - d * m * (0.4 + 0.8 * h(1));
                let e = o - d * m * (0.8 + sp * 0.09 * h(2));
                let col = if i % 3 == 0 { POTS[b.who].base } else { INK };
                c.stroke(
                    &pressed(
                        &[o, o.lerp(e, 0.5), e],
                        lw * (0.5 + 1.2 * h(1)),
                        0.1,
                        0.8,
                        i,
                    ),
                    Brush::dry(i + two, 0.15, 0.5),
                    0.9,
                    col,
                );
            }
        }
    }
    for h in &f.hits {
        burst(&mut c, f, v, h, lw, tick, true);
    }
    for r in &f.ribbons {
        swoosh(&mut c, v, r, f.fighters[r.fighter].who, lw, tick);
    }
    if let Some((p, a)) = f.blast {
        blast(&mut c, v, p, a, f.fighters[0].who, lw);
    }
    dust(&mut c, f, v, lw);
    c
}

/// Where the blow is that stops the film, whose it is, and the colour of what is hit.
fn impact(f: &Frame, v: &View) -> (Vec2, usize, Rgb) {
    if let Some((p, a)) = f.blast
        && a < 0.1
    {
        let w = f.fighters[0].who;
        // the blast is at the border, the rays come in from there
        let q = v.px(p).clamp(Vec2::ZERO, v.size);
        return (q, w, POTS[w].base);
    }
    f.hits
        .iter()
        .filter(|h| heavy(h))
        .min_by(|a, b| a.age.total_cmp(&b.age))
        .map_or((v.size * 0.5, 0, INK), |h| {
            let (a, b) = (f.fighters[h.hit.attacker].who, f.fighters[h.hit.victim].who);
            (v.px(h.hit.pos), a, POTS[b].base)
        })
}

fn dust(c: &mut Canvas, f: &Frame, v: &View, lw: f32) {
    for (e, age) in &f.events {
        let (n, r, life) = match e.kind {
            "land" => (5, 0.26 + 0.2 * e.power, 0.55),
            "slam" => (9, 0.5 + 0.25 * e.power, 0.8),
            "dash" => (5, 0.34, 0.5),
            "skid" => (4, 0.24, 0.45),
            "step" if e.power > 0.42 => (2, 0.17, 0.35),
            _ => continue,
        };
        let a = (age * FPS / 2.0).floor() * 2.0 / FPS / life;
        if a >= 1.0 || e.at.y > 0.6 && floor_at(e.at).is_none() {
            continue;
        }
        let y = floor_at(e.at).unwrap_or(0.0);
        let away = f.fighters.get(e.fighter).map_or(1.0, |b| -b.facing);
        let m = v.metre(e.at);
        let id = (e.t * 97.0) as u32;
        let p: Vec<_> = (0..n)
            .map(|i| {
                let h = |k: u32| hash(id + i * 5 + k);
                let s = if matches!(e.kind, "dash" | "skid") {
                    away * (0.2 + h(0))
                } else {
                    (h(0) - 0.5) * 2.6
                };
                let g = 1.0 - (1.0 - a).powi(3);
                let x = e.at.x + s * r * 3.4 * (0.35 + 0.65 * g);
                let up = r * (0.35 + 1.5 * g * h(1));
                let rr = r * (0.5 + 0.6 * h(2)) * (0.55 + 0.6 * g) * (1.0 - 0.35 * a);
                (
                    v.px(vec3(x, y + up, 0.2)),
                    rr * m,
                    (a * 1.15 + 0.2 * h(3) - 0.1).clamp(0.0, 1.0),
                )
            })
            .collect();
        smoke(c, &p, SMOKE, lw * 0.8, id);
    }
}

/// Somebody has left the picture for good: a pillar of paint at the border.
fn blast(c: &mut Canvas, v: &View, p: Vec3, a: f32, who: usize, lw: f32) {
    let n = (a * FPS) as u32;
    let two = n / 2;
    let pot = POTS[who];
    let m = v.metre(p);
    let q = v.px(p);
    let q = q.clamp(vec2(-0.05, -0.05) * v.size, v.size * 1.05);
    let home = v.px(vec3(0.0, 2.0, 0.0));
    let d = (home - q).normalize_or(vec2(-0.8, 0.6));
    let side = vec2(-d.y, d.x);
    if n < 12 {
        // a beam that goes back into the picture, ragged, thinner with every drawing
        let k = 1.0 - (n as f32 / 12.0).powi(2);
        let far = v.size.length() * lerp(0.45, 1.0, smooth(0.0, 3.0, n as f32));
        for (w, col, s) in [
            (1.18, INK, 0),
            (1.0, pot.shade, 0),
            (0.72, pot.base, 3),
            (0.36, pot.light, 6),
        ] {
            let wide = m * 2.6 * k * w + lw;
            let mut l = vec![q - d * m * 2.0];
            let pts = 11;
            for sgn in [1.0, -1.0] {
                let mut row = vec![];
                for i in 0..pts {
                    let t = i as f32 / pts as f32;
                    let j = hash(two * 31 + i * 3 + s + if sgn > 0.0 { 0 } else { 77 });
                    let tooth = if i % 2 == 0 { 0.62 } else { 1.0 };
                    row.push(
                        q + d * far * (t + 0.05 * j)
                            + side * sgn * wide * (1.0 - t).powf(0.7) * tooth * (0.75 + 0.5 * j),
                    );
                }
                if sgn > 0.0 {
                    row.push(q + d * far);
                    l.extend(row);
                } else {
                    l.extend(row.into_iter().rev());
                }
            }
            c.fill(&[l], 1.0, |x, y| gouache(col, x, y, d, lw * 4.0, 4));
        }
    }
    if n < 14 {
        // hairs of the brush along the beam
        for i in 0..18u32 {
            let h = |j: u32| hash(two * 23 + i * 5 + j + 500);
            let far = v.size.length();
            let k = 1.0 - (n as f32 / 14.0).powi(2);
            let (a, l) = (far * 0.75 * h(0), far * (0.10 + 0.25 * h(1)));
            let o = side * (h(2) - 0.5) * m * 5.6 * (1.0 - a / far);
            let (x, y) = (q + d * a + o, q + d * (a + l) + o * 0.8);
            let col = [INK, pot.light, pot.base][(i % 3) as usize];
            c.stroke(
                &pressed(
                    &[x, x.lerp(y, 0.5), y],
                    lw * (0.8 + 2.4 * h(3)) * k,
                    0.3,
                    0.7,
                    i,
                ),
                Brush::dry(i + two, 0.15, 0.4),
                1.0,
                col,
            );
        }
    }
    if n < 9 {
        let r = m * (2.6 + 2.6 * (1.0 - (-(n as f32) * 0.5).exp()));
        c.fill(&[star(q, r * 1.12, 15, 0.52, d, two)], 1.0, |_, _| INK);
        c.fill(&[star(q, r, 14, 0.5, d, two + 1)], 1.0, |x, y| {
            gouache(pot.base, x, y, d, lw * 4.0, 4)
        });
        c.fill(&[star(q, r * 0.6, 11, 0.5, d, two + 2)], 1.0, |_, _| {
            pot.light
        });
    }
    // paint rains back
    let t = two as f32 * 2.0 / FPS;
    let mut l = vec![];
    for i in 0..34u32 {
        let h = |k: u32| hash(i * 7 + k + 900);
        let an = d.y.atan2(d.x) + (h(0) - 0.5) * 2.4;
        let sp = m * (3.0 + 11.0 * h(1));
        let at = q + dir(an) * sp * (1.0 - (-t * 2.6).exp()) / 2.0 + vec2(0.0, m * 3.4 * t * t);
        let r = m * (0.10 + 0.24 * h(2) * h(2)) * (1.0 - smooth(0.6, 1.7, t));
        if r > 1.0 {
            l.push(drop_shape(
                at,
                dir(an) * m * (0.8 * (-t * 3.0).exp()) + vec2(0.0, m * 0.25 * t),
                r,
                i,
            ));
        }
    }
    inked(c, &l, lw * 1.3, pot.base, two);
    if n > 4 {
        let a = ((t - 0.16) / 1.3).clamp(0.0, 1.0);
        if a < 1.0 {
            let p: Vec<_> = (0..13u32)
                .map(|i| {
                    let h = |k: u32| hash(i * 5 + k + 300);
                    let an = d.y.atan2(d.x) + (h(0) - 0.5) * 2.2;
                    (
                        q + dir(an) * m * (0.8 + 4.5 * h(1) * (0.35 + a)),
                        m * (0.5 + 0.8 * h(2)) * (1.0 - 0.3 * a),
                        (a * 1.1 + 0.25 * h(3) - 0.1).clamp(0.0, 1.0),
                    )
                })
                .collect();
            smoke(
                c,
                &p,
                [
                    mix(pot.base, SMOKE[0], 0.55),
                    mix(pot.shade, SMOKE[1], 0.35),
                ],
                lw * 1.2,
                40,
            );
        }
    }
}

/// In front of the fighters.
pub fn front(cast: &Cast, f: &Frame, v: &View, tick: u32, mood: &Mood) -> Canvas {
    let mut c = Canvas::new(v.size.x as usize, v.size.y as usize);
    let lw = weight(&c);
    let two = tick / 2;
    if mood.impact {
        return c;
    }
    rain(&mut c, tick, 0.55);
    for h in &f.hits {
        hit(&mut c, f, v, h, lw, tick);
    }
    motes(&mut c, f, v, lw, tick);
    for b in f.fighters.iter().filter(|b| !b.gone) {
        let m = v.metre(b.root);
        let pot = POTS[b.who];
        let change = if b.change > 0.0 && b.change < 1.0 {
            1.0
        } else {
            0.0f32
        };
        let over = ((b.fill - 1.0) / 0.3).clamp(0.0, 1.0);
        let k = change.max(b.charge).max(over * 0.35);
        // sparks jump off the overfull body, each stays for two pictures
        if k > 0.1 {
            let model = &cast.models[b.who];
            let j = |s: u32| {
                let i = (hash(s) * 40.0) as usize % model.bones.len().min(40);
                v.px(b.world.transform_point3(b.bones[i].translation.into()))
            };
            let n = (1.0 + 4.0 * k) as u32;
            for i in 0..n {
                let s = two * 13 + i * 3;
                if hash(s + 2) > 0.25 + 0.6 * k {
                    continue;
                }
                let a = j(s);
                // outwards, never across the face
                let o = a - v.px(b.root + vec3(0.0, 1.2, 0.0));
                let d = dir(o.y.atan2(o.x) + (hash(s + 1) - 0.5) * 1.4)
                    * m
                    * (0.7 + 1.1 * k * hash(s + 5));
                bolt(
                    &mut c,
                    a,
                    a + d,
                    m * 0.20,
                    lw * (0.6 + 0.8 * k),
                    mix(pot.light, pot.other, 0.3),
                    s,
                );
            }
        }
        if b.charge > 0.05 {
            // light is drawn towards the fist
            let i = model_bone(cast, b.who, "rhand");
            let at = v.px(b.world.transform_point3(b.bones[i].translation.into()));
            for i in 0..12u32 {
                let h = |k: u32| hash(i * 9 + k);
                let t = (h(0) + tick as f32 / 9.0).fract();
                let an = h(1) * TAU + 0.8 * t;
                let r = m * (0.45 + 2.6 * (1.0 - t));
                let (p, q) = (
                    at + dir(an) * r,
                    at + dir(an - 0.12) * (r + m * 0.6 * (1.0 - t) + 4.0),
                );
                c.stroke(
                    &[(q, 0.3), (p.lerp(q, 0.3), lw * 1.9), (p, lw * 0.8)],
                    Brush::wet(i),
                    1.0,
                    INK,
                );
                c.stroke(
                    &[(q, 0.2), (p.lerp(q, 0.3), lw * 1.1), (p, lw * 0.4)],
                    Brush::wet(i),
                    1.0,
                    if i % 3 == 0 { pot.light } else { pot.base },
                );
            }
        }
        if change > 0.0 {
            // rings of paint break loose at the start and fly outwards
            let n = (b.change * 0.72 * FPS) as u32 / 2;
            let at = v.px(b.root + vec3(0.0, 1.15, 0.0));
            let mut l = vec![];
            for i in 0..22u32 {
                let h = |k: u32| hash(i * 7 + k + 40);
                let t = n as f32 / 9.0;
                let an = (i as f32 + h(0)) / 22.0 * TAU;
                let r = m * (1.1 + (2.2 + 2.0 * h(1)) * (1.0 - (1.0 - t).powi(3)));
                let s = m * (0.05 + 0.13 * h(2)) * (1.0 - t);
                if s > 1.0 {
                    l.push(drop_shape(
                        at + dir(an) * r,
                        dir(an) * m * 0.7 * (1.0 - t),
                        s,
                        i,
                    ));
                }
            }
            inked(&mut c, &l, lw, pot.other, two);
        }
    }
    c
}

fn model_bone(cast: &Cast, who: usize, n: &str) -> usize {
    cast.models[who].bone(n)
}

/// The star of a blow. A long freeze has it behind the two, so that the pose stays the picture.
fn burst(c: &mut Canvas, f: &Frame, v: &View, h: &HitNow, lw: f32, tick: u32, behind: bool) {
    let k = &h.hit;
    let a = POTS[f.fighters[k.attacker].who];
    let (at, m) = (v.px(k.pos + vec3(0.0, 0.0, 0.3)), v.metre(k.pos));
    let n = (h.age * FPS) as u32;
    let p = if k.blocked { k.power * 0.8 } else { k.power };
    let d = (v.px(k.pos + k.dir * 0.5) - at).normalize_or_zero();
    let long = k.stop >= 0.1;
    if behind && !long || k.kind == Kind::Grab {
        return;
    }
    // how many drawings the star has
    let last = if long {
        (k.stop * FPS) as u32 + 2
    } else {
        (2.0 + p * 3.0) as u32
    };
    if n >= last {
        return;
    }
    let small = if long && !behind {
        if n < 2 { 0.5 } else { 0.36 }
    } else {
        1.0
    };
    let r = m
        * (0.45 + 1.15 * p)
        * [0.6, 1.12, 1.0][(n as usize).min(2)]
        * (1.0 + 0.016 * n as f32 + 0.05 * f32::from(n / 2 % 2 == 1))
        * small;
    let s = (k.t * 313.0) as u32 + tick / if long { 2 } else { 1 };
    let rays = 7 + (p * 7.0 * small) as usize;
    let open = smooth(
        if long { last as f32 - 4.0 } else { 1.0 },
        last as f32,
        n as f32,
    );
    c.fill(&[star(at + lw, r * 1.18, rays, 0.42, d, s)], 1.0, |_, _| {
        INK
    });
    if behind && k.stop > 0.3 {
        focus(c, at, m * 2.3, 34, 0.03, INK, 0.9, tick / 2);
        focus(c, at, m * 2.8, 12, 0.012, a.shade, 0.9, tick / 2 + 9);
    }
    if open < 0.6 {
        c.fill(&[star(at, r, rays, 0.42, d, s)], 1.0, |x, y| {
            gouache(a.base, x, y, d, lw * 2.5, 2)
        });
        c.fill(
            &[star(at, r * 0.72, rays - 1, 0.44, d, s + 1)],
            1.0,
            |_, _| a.light,
        );
        let hole = r * lerp(0.36, 0.62, open);
        c.fill(
            &[star(at + d * r * 0.05, hole, 6, 0.45, d, s + 2)],
            1.0,
            |_, _| if n == 0 { INK } else { rgb(0xfffbf0) },
        );
    } else {
        // the last drawing is hollow
        let m = Mask::poly(&[star(at, r * 0.95, rays, 0.36, d, s)], c.w, c.h);
        c.cut(&m);
    }
}

fn hit(c: &mut Canvas, f: &Frame, v: &View, h: &HitNow, lw: f32, tick: u32) {
    let k = &h.hit;
    let (a, b) = (
        POTS[f.fighters[k.attacker].who],
        POTS[f.fighters[k.victim].who],
    );
    let at = v.px(k.pos + vec3(0.0, 0.0, 0.3));
    let m = v.metre(k.pos);
    let n = (h.age * FPS) as u32;
    let id = (k.t * 313.0) as u32;
    let p = if k.blocked { k.power * 0.8 } else { k.power };
    let d = (v.px(k.pos + k.dir * 0.5) - at).normalize_or_zero();
    let long = k.stop > 0.3;
    burst(c, f, v, h, lw, tick, false);
    if long && n < (k.stop * FPS) as u32 {
        // held: bolts crawl out of the star
        for i in 0..(5.0 * p) as u32 {
            let s = tick / 2 * 11 + i;
            let d = dir(hash(s) * TAU);
            let col = if i % 2 == 0 {
                a.light
            } else {
                mix(b.light, b.base, 0.3)
            };
            bolt(
                c,
                at + d * m * 0.5,
                at + d * m * (1.6 + 1.6 * hash(s + 1)),
                m * 0.28,
                lw * 1.2,
                col,
                s,
            );
        }
    }
    // streaks that leave the blow
    let t = (h.action_age * FPS).floor() / FPS;
    if t < 0.24 && k.kind != Kind::Grab {
        for i in 0..(6.0 + 10.0 * p) as u32 {
            let q = |j: u32| hash(id + i * 6 + j);
            let an = d.y.atan2(d.x) + (q(0) - 0.5) * if k.blocked { 5.0 } else { 3.0 };
            let e = 1.0 - (1.0 - t / 0.24).powi(3);
            let r0 = m * (0.5 + p * (0.8 + 1.6 * q(1)) * (0.4 + e));
            let l = m * p * (0.4 + 0.9 * q(2)) * (1.0 - e);
            let w = lw * (0.7 + 1.6 * q(3)) * (1.0 - 0.5 * e);
            let (x, y) = (at + dir(an) * r0, at + dir(an) * (r0 + l));
            c.stroke(
                &pressed(&[x, x.lerp(y, 0.5), y], w, 0.5, 0.5, i),
                Brush::dry(id + i, 0.1, 0.4),
                1.0,
                if i % 3 == 0 { a.light } else { INK },
            );
        }
    }
    // paint knocked out of the one who is hit, held on twos
    let t = (h.action_age * FPS / 2.0).floor() * 2.0 / FPS;
    if !k.blocked && t < 0.75 && k.kind != Kind::Grab {
        let full = f.fighters[k.victim].fill.min(1.0);
        let n = ((4.0 + 20.0 * p) * (0.35 + full)) as u32;
        let (mut paint, mut ink) = (vec![], vec![]);
        for i in 0..if t > 0.0 { n } else { 0 } {
            let q = |j: u32| hash(id * 3 + i * 6 + j);
            let an = (-d.y).atan2(d.x) + (q(0) - 0.5) * 2.4;
            let sp = (3.0 + 10.0 * q(1)) * (0.5 + 0.8 * p);
            let vel = vec3(an.cos() * sp, an.sin() * sp + 1.5, 0.0);
            let e = (1.0 - (-3.0 * t).exp()) / 3.0;
            let pos = k.pos + vel * e + vec3(0.0, -7.0 * t * t, 0.3);
            let now = vel * (-3.0 * t).exp() + vec3(0.0, -14.0 * t, 0.0);
            let s = v.px(pos);
            let w = v.px(pos + now * 0.035) - s;
            let r = m * (0.04 + 0.11 * q(2) * q(2) + 0.03 * p) * (1.0 - smooth(0.35, 0.75, t));
            if r > lw * 0.9 {
                if i % 4 == 3 {
                    ink.push(drop_shape(s, w, r * 0.8, i))
                } else {
                    paint.push(drop_shape(s, w, r, i))
                }
            }
        }
        inked(c, &paint, lw * 0.8, b.base, tick / 2);
        c.fill(&ink, 1.0, |_, _| INK);
        let hot: Vec<Vec<Vec2>> = paint
            .iter()
            .step_by(2)
            .map(|p| {
                let o = p.iter().take(9).sum::<Vec2>() / 9.0;
                p.iter()
                    .take(9)
                    .map(|q| o + (*q - o) * 0.45 - lw * 0.4)
                    .collect()
            })
            .collect();
        c.fill(&hot, 1.0, |_, _| b.light);
    }
    if p > 0.55 && !k.blocked {
        let t = ((h.action_age * FPS / 2.0).floor() * 2.0 / FPS - 0.08) / 0.62;
        if (0.0..1.0).contains(&t) {
            let puffs: Vec<_> = (0..(5.0 + 8.0 * p) as u32)
                .map(|i| {
                    let q = |j: u32| hash(id + i * 7 + j + 70);
                    let an = d.y.atan2(d.x) + (q(0) - 0.5) * 3.6;
                    let g = 1.0 - (1.0 - t).powi(2);
                    (
                        at + dir(an) * m * p * (0.4 + 1.9 * q(1) * g),
                        m * p * (0.12 + 0.22 * q(2)) * (0.7 + 0.6 * t) * (1.0 - 0.3 * t),
                        (t * 1.15 + 0.3 * q(3) - 0.1).clamp(0.0, 1.0),
                    )
                })
                .collect();
            smoke(c, &puffs, SMOKE, lw * 0.9, id);
        }
    }
}

fn motes(c: &mut Canvas, f: &Frame, v: &View, lw: f32, tick: u32) {
    for m in &f.motes {
        let at = v.px(m.pos);
        let me = v.metre(m.pos);
        // three drawings, one after the other, each held for three
        let s = m.id * 3 + (tick / 3 + m.id) % 3;
        let r = me * m.size * 2.0;
        let vel = v.px(m.pos + m.vel * 0.05) - at;
        let taker = f
            .fighters
            .iter()
            .min_by(|a, b| a.root.distance(m.pos).total_cmp(&b.root.distance(m.pos)));
        let mut col = MOTE;
        if let Some(i) = m.from {
            col[0] = mix(
                POTS[f.fighters[i].who].base,
                MOTE[0],
                smooth(0.2, 0.7, m.age),
            );
        }
        if let Some(b) = taker {
            col[0] = mix(col[0], POTS[b.who].base, m.pull);
        }
        if vel.length() > r * 1.2 || m.pull > 0.3 {
            let l = vel.clamp_length(r * 1.5, me * 1.4);
            let t = [
                (at - l, 0.3),
                (at - l * 0.4, r * 0.34 + lw * 0.8),
                (at, r * 0.55 + lw),
            ];
            c.stroke(&t, Brush::wet(s), 1.0, INK);
            c.stroke(
                &t.map(|p| (p.0, (p.1 - lw * 0.9).max(0.3))),
                Brush::dry(s, 0.0, 0.0),
                1.0,
                col[0],
            );
        }
        let shape = |r: f32, k: u32| {
            // four points, like a spark that was drawn quickly
            let tilt = 0.25 * (hash(s + k) - 0.5);
            let mut p = vec![];
            for i in 0..8 {
                let a = i as f32 / 8.0 * TAU + tilt;
                let q = if i % 2 == 1 {
                    0.42
                } else if i % 4 == 0 {
                    0.85
                } else {
                    1.35
                };
                p.push(at + dir(a) * r * q * (0.85 + 0.3 * hash(s * 9 + i + k)));
            }
            p
        };
        if r < lw {
            continue;
        }
        let ink: Vec<Vec2> = shape(r + lw * 1.7, 0);
        c.fill(&[ink], 1.0, |_, _| INK);
        c.fill(&[shape(r, 0)], 1.0, |_, _| col[0]);
        c.fill(&[shape(r * 0.72, 1)], 1.0, |_, _| col[1]);
        c.fill(&[shape(r * 0.38, 2)], 1.0, |_, _| col[2]);
    }
}

/// Rain as an inker flicks it: thin, slanted, new in every second picture, only light where it is dark.
fn rain(c: &mut Canvas, tick: u32, a: f32) {
    let s = size(c);
    let u = s.y / 720.0;
    let d = vec2(-0.20, 1.0).normalize();
    let mut l = vec![];
    for i in 0..46u32 {
        let h = |k: u32| hash(tick / 2 * 131 + i * 4 + k);
        let p = vec2(h(0) * 1.2, h(1) * 1.1 - 0.1) * s;
        let len = u * (30.0 + 85.0 * h(2));
        l.push((
            vec![
                (p, 0.2),
                (p + d * len * 0.6, u * (0.45 + 0.6 * h(3))),
                (p + d * len, 0.2),
            ],
            Brush::dry(i, 0.1, 0.0),
        ));
    }
    let m = Mask::strokes(&l, c.w, c.h);
    c.lay(&m, a, |_, _| rgb(0xcfc6c0));
}
