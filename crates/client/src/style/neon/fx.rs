//! Everything that is light and not a fighter: trails, the signs that blows light up, sparks, glass, the giant.
//! All of it is worked out from the time alone, so any moment can be drawn without the ones before it.
use super::glass::{Air, GLASS, Layers, View, bulb, tube};
use super::sign::{Drawing, Sign, bent, curve, length};
use super::{HUES, WHITE};
use godot::builtin::Color;
use gutterglow_stage::ease::{hash, lerp, smooth};
use gutterglow_stage::fight::{EDGE, Kind};
use gutterglow_stage::show::{Cast, Frame, HitNow, Sampling, Show};
use gutterglow_stage::{Vec3, vec3};

type Hue = [f32; 3];

fn mix(a: Hue, b: Hue, t: f32) -> Hue {
    [0, 1, 2].map(|i| lerp(a[i], b[i], t))
}

/// A tube with its halo, not on a body.
pub fn neon(l: &mut Layers, v: &View, p: &[Vec3], r: f32, h: Hue, lit: f32) {
    tube(&mut l.glass.tris, p, r, h, GLASS, v, |_| lit);
    if lit > 0.02 {
        air(l, v).band(p, r * 7.0, h, 0.0, 0.05, |_| lit * 0.45);
    }
}
pub fn air<'a>(l: &'a mut Layers, v: &View) -> Air<'a> {
    Air {
        tris: &mut l.air.tris,
        view: *v,
    }
}

/// Light painting: what the lines of a fast body leave in the air. The moments lie on a fixed grid of action time, so
/// the drawings stand still while the body goes on.
#[allow(clippy::too_many_arguments)]
pub fn trails(
    l: &mut Layers,
    v: &View,
    show: &Show,
    cast: &Cast,
    f: &Frame,
    i: usize,
    sign: &Sign,
    now: &Drawing,
    lit: &[f32],
) {
    const STEP: f32 = 1.0 / 110.0;
    let fill = f.fighters[i].fill;
    let keep = 0.13 + 0.12 * fill.min(1.0) + 0.10 * (fill - 1.0).max(0.0) / 0.3;
    let first = (f.action_t / STEP).floor() as i32;
    let n = (keep / STEP) as i32;
    let mut last: Option<(Drawing, Vec<Vec<f32>>)> = None;
    let mut old = now.clone();
    let mut then = f.action_t;
    for k in 0..n {
        let g = first - k;
        if g < 1 {
            break;
        }
        let at = g as f32 * STEP;
        let b = show.body(i, show.fight.clock.real(at), Sampling::default());
        if b.gone {
            continue;
        }
        let d = sign.draw(cast, &b, v.eye);
        let age = (f.action_t - at) / keep;
        let fade = (1.0 - age).max(0.0).powf(1.7);
        let dt = (then - at).max(1e-3);
        let mut light = vec![];
        for (j, (p, q)) in d.iter().zip(&old).enumerate() {
            let on = lit[j];
            light.push(
                p.iter()
                    .zip(q)
                    .map(|(a, b)| {
                        let s = a.distance(*b) / dt;
                        if s > 90.0 {
                            return 0.0;
                        }
                        on * fade * smooth(5.0, 15.0, s) / (1.0 + s * 0.02)
                    })
                    .collect::<Vec<f32>>(),
            );
        }
        let mut a = air(l, v);
        for j in 0..d.len() {
            let line = &sign.lines[j];
            if lit[j] < 0.05 {
                continue;
            }
            let h = HUES[b.who][line.gas];
            if let Some((q, m)) = &last {
                a.sheet(
                    &d[j],
                    &q[j],
                    h,
                    &scaled(&light[j], 0.085),
                    &scaled(&m[j], 0.085),
                );
            }
            // whole drawings, spaced
            if g % 4 == 0 && light[j].iter().any(|x| *x > 0.01) {
                let c = &light[j];
                let e = (c.len() - 1) as f32;
                a.band(&d[j], line.r * 0.9, h, 1.0, -0.02, |t| {
                    c[(t * e) as usize] * 0.75
                });
                a.band(&d[j], line.r * 4.5, h, 0.0, -0.02, |t| {
                    c[(t * e) as usize] * 0.4
                });
            }
        }
        last = Some((d.clone(), light));
        old = d;
        then = at;
    }
}
fn scaled(a: &[f32], k: f32) -> Vec<f32> {
    a.iter().map(|x| x * k).collect()
}

/// On from `a`, off at `b`, with a stutter at both ends.
fn burns(t: f32, a: f32, b: f32, seed: u32) -> f32 {
    if t < a || t > b + 0.12 {
        return 0.0;
    }
    let h = hash(seed * 7 + (t * 40.0) as u32);
    if t > b {
        return if h < 0.35 { 0.5 } else { 0.0 };
    }
    if t < a + 0.02 {
        1.35
    } else if t < a + 0.07 && h < 0.3 {
        0.35
    } else {
        0.92 + 0.12 * h
    }
}

/// A piece of a sign made of light: it burns, dies, stays as dead glass for a moment, breaks and falls.
#[allow(clippy::too_many_arguments)]
fn piece(
    l: &mut Layers,
    v: &View,
    p: &[Vec3],
    r: f32,
    h: Hue,
    (age, fall_age): (f32, f32),
    (on, off): (f32, f32),
    seed: u32,
    k: f32,
) {
    if age < on {
        return;
    }
    let lit = burns(age, on, off, seed) * k;
    let drop = fall_age - 0.05 - 0.1 * hash(seed + 5);
    if drop.is_nan() && age > off && lit <= 0.0 {
        return;
    }
    if age <= off + 0.12 || drop <= 0.0 {
        neon(l, v, p, r, h, lit);
        return;
    }
    // no second age: it goes without remains
    if drop > 0.5 || drop.is_nan() {
        return;
    }
    // in short lengths, turning
    let n = (length(p) / 0.35).ceil().clamp(1.0, 14.0) as usize;
    let total = length(p);
    for i in 0..n {
        let s = seed * 13 + i as u32;
        let q = super::glass::part(
            p,
            total * i as f32 / n as f32,
            total * (i as f32 + 0.86) / n as f32,
        );
        if q.len() < 2 || hash(s + 11) < 0.45 {
            continue;
        }
        let m = q.iter().fold(Vec3::ZERO, |a, b| a + *b) / q.len() as f32;
        let vel = vec3(hash(s) - 0.5, hash(s + 1) * 0.8, hash(s + 2) - 0.3) * 2.2;
        let go = m + vel * drop - Vec3::Y * (5.2 * drop * drop);
        let a = (hash(s + 3) - 0.5) * 9.0 * drop;
        let (sn, cs) = a.sin_cos();
        let shrink = 1.0 - smooth(0.22, 0.5, drop);
        let q: Vec<Vec3> = q
            .iter()
            .map(|x| {
                let d = (*x - m) * shrink.max(0.05);
                go + vec3(d.x * cs - d.y * sn, d.x * sn + d.y * cs, d.z)
            })
            .collect();
        let ember = if hash(s + (age * 20.0) as u32) < 0.16 {
            0.3
        } else {
            0.0
        };
        tube(&mut l.glass.tris, &q, r * shrink, h, GLASS, v, |_| ember);
    }
}

/// Zigzag star round `at`, in the plane of the picture. `long`: drawn out along `dir`.
#[allow(clippy::too_many_arguments)]
fn star(
    v: &View,
    at: Vec3,
    n: usize,
    r0: f32,
    r1: f32,
    dir: Vec3,
    long: f32,
    seed: u32,
) -> Vec<Vec3> {
    let tilt = hash(seed) * 0.6;
    (0..n * 2)
        .map(|i| {
            let a = (i as f32 + tilt) / (n * 2) as f32 * std::f32::consts::TAU;
            let d = v.right * a.cos() + v.up * a.sin();
            let j = 0.82 + 0.36 * hash(seed + i as u32 * 3);
            let r = if i % 2 == 0 { r1 * j } else { r0 };
            at + d * r * (1.0 + long * d.dot(dir).max(0.0))
        })
        .collect()
}

pub fn hit(l: &mut Layers, v: &View, f: &Frame, h: &HitNow, calm: bool) {
    let (p, kind) = (h.hit.power, h.hit.kind);
    let seed = (h.hit.t * 1000.0) as u32;
    let who = f.fighters[h.hit.attacker].who;
    let foe = f.fighters[h.hit.victim].who;
    let gain = if calm { 0.6 } else { 1.0 };
    let back = v.back();
    let at = h.hit.pos;
    let clash = kind == Kind::Clash;
    let smash = kind == Kind::Smash;
    let (t, a) = (h.age, h.action_age);
    let ages = (t, a - h.hit.stop * 0.03);
    let two = |x: f32, i: usize| -> Hue {
        if clash {
            // each side of the picture in the colour of who stands there
            let left = usize::from((f.fighters[h.hit.attacker].root.x < at.x) != (x < 0.0));
            HUES[if left == 0 { who } else { foe }][i % 2]
        } else {
            HUES[who][i % 2]
        }
    };
    if !smash {
        let r = if h.hit.blocked { 0.55 } else { 0.55 + 1.15 * p } * if clash { 1.7 } else { 1.0 };
        let n = if clash { 13 } else { 7 + (p * 5.0) as usize };
        let hold = 0.08 + h.hit.stop + 0.09 * p;
        let slam = kind == Kind::Slam;
        // a middling blow gets a fan of arcs that runs the way the other one goes
        let fan = !slam && !clash && kind != Kind::Launcher && p < 0.6;
        let far = at - back * 0.75;
        // 1: a small star in front, white hot; 2: the large one behind the bodies; 3 and 4: rays, one ring after the other
        let core = bent(
            &star(
                v,
                at + back * 0.45,
                n.min(8),
                0.10 + 0.10 * p,
                0.24 + 0.32 * p,
                h.hit.dir,
                0.3,
                seed,
            ),
            true,
            0.02,
        );
        piece(
            l,
            v,
            &core,
            0.013 + 0.010 * p,
            mix(two(1.0, 0), WHITE, 0.55),
            ages,
            (0.0, 0.07 + h.hit.stop * 0.6),
            seed,
            1.25 * gain,
        );
        if fan {
            let d = (h.hit.dir - back * h.hit.dir.dot(back)).normalize_or(v.right);
            let d = if h.hit.blocked { -d } else { d };
            let side = d.cross(back);
            for k in 0..3usize {
                let q = r * (0.62 + 0.42 * k as f32);
                let wide = 1.0 - 0.13 * k as f32;
                let arc: Vec<Vec3> = (0..=10)
                    .map(|i| {
                        let a = (i as f32 / 5.0 - 1.0) * wide;
                        far + d * (a.cos() * q) + side * (a.sin() * q)
                    })
                    .collect();
                piece(
                    l,
                    v,
                    &arc,
                    0.026 - 0.004 * k as f32,
                    two(1.0, k),
                    ages,
                    (0.02 + 0.035 * k as f32, hold + 0.03 * k as f32),
                    seed + 1 + k as u32,
                    gain,
                );
            }
        } else if slam {
            // half a star, flat on the ground
            let m = 9;
            let s: Vec<Vec3> = (0..=m * 2)
                .map(|i| {
                    let a = i as f32 / (m * 2) as f32 * std::f32::consts::PI;
                    let q = if i % 2 == 0 {
                        0.62
                    } else {
                        1.0 + 0.3 * hash(seed + i as u32)
                    } * r;
                    vec3(at.x + a.cos() * q * 1.5, at.y + a.sin() * q * 0.95, -0.9)
                })
                .collect();
            piece(
                l,
                v,
                &bent(&s, false, 0.05),
                0.018 + 0.014 * p,
                two(1.0, 0),
                ages,
                (0.025, hold),
                seed + 1,
                gain,
            );
        } else {
            let long = if kind == Kind::Launcher { 1.0 } else { 0.25 };
            let s = star(v, far, n, r * 0.52, r, h.hit.dir, long, seed + 9);
            if clash {
                let m = s.len() / 2;
                let k = s.len();
                for w in 0..2 {
                    let q: Vec<Vec3> = (0..=m).map(|i| s[(w * m + i + k - m / 2) % k]).collect();
                    let side = q.iter().map(|x| (*x - at).dot(v.right)).sum::<f32>();
                    piece(
                        l,
                        v,
                        &bent(&q, false, 0.05),
                        0.034,
                        two(side, 0),
                        ages,
                        (0.025, hold),
                        seed + w as u32,
                        gain,
                    );
                }
            } else {
                piece(
                    l,
                    v,
                    &bent(&s, true, 0.05),
                    0.018 + 0.014 * p,
                    two(1.0, 0),
                    ages,
                    (0.025, hold),
                    seed + 1,
                    gain,
                );
            }
        }
        let rays = n * 2;
        for ring in 0..if p > 0.55 { 2 } else { 1 } {
            for i in 0..rays {
                let s = seed + 40 + (ring * 50 + i) as u32;
                if hash(s) < 0.22 || (fan && ring == 0 && i % 2 == 0) {
                    continue;
                }
                let ang = (i as f32 + 0.5 * ring as f32 + 0.3 * hash(s + 1)) / rays as f32
                    * std::f32::consts::TAU;
                let d = v.right * ang.cos() + v.up * ang.sin();
                if slam && d.y < 0.12
                    || fan && d.dot(h.hit.dir) * if h.hit.blocked { -1.0 } else { 1.0 } < 0.1
                {
                    continue;
                }
                let long = 1.0 + 0.45 * d.dot(h.hit.dir).max(0.0);
                let (r0, r1) = if ring == 0 {
                    (1.10, 1.38 + 0.25 * hash(s + 2))
                } else {
                    (1.62, 1.85 + 0.35 * hash(s + 2))
                };
                let on = 0.05 + 0.045 * ring as f32;
                let pulse = if h.frozen && ((t * 14.0) as usize + i).is_multiple_of(3) && !calm {
                    0.3
                } else {
                    1.0
                };
                piece(
                    l,
                    v,
                    &[far + d * (r * r0 * long), far + d * (r * r1 * long)],
                    0.015 + 0.012 * p,
                    two(ang.cos(), i + ring),
                    ages,
                    (on, hold - 0.05 + 0.05 * ring as f32),
                    s,
                    gain * pulse,
                );
            }
        }
    } else {
        casino(l, v, f, h, ages, gain, calm);
    }
    // sparks in the gas of the one who was hit, some white
    let n = (10.0 + 46.0 * p * p + if smash { 40.0 } else { 0.0 }) as u32;
    let s = a.max(0.0) + t.min(h.hit.stop) * 0.05;
    for i in 0..n {
        let q = seed + 500 + i * 5;
        let life = 0.22 + 0.55 * hash(q);
        if s > life {
            continue;
        }
        let ang = hash(q + 1) * std::f32::consts::TAU;
        let mut d = v.right * ang.cos() + v.up * ang.sin() + back * (hash(q + 2) - 0.4);
        d = (d + h.hit.dir * 0.8).normalize_or(Vec3::Y);
        let sp = (3.0 + 13.0 * hash(q + 3).powi(2)) * (0.5 + p);
        let way = |t: f32| at + d * (sp * (1.0 - (-3.2 * t).exp()) / 3.2) - Vec3::Y * (4.0 * t * t);
        let h2 = if hash(q + 4) < 0.25 {
            WHITE
        } else {
            HUES[if h.hit.blocked { who } else { foe }][(i % 3 == 0) as usize]
        };
        let k = (1.0 - s / life).powf(0.7) * smooth(0.0, 0.05, s);
        air(l, v).band(
            &[way((s - 0.022).max(0.0)), way(s)],
            0.008 + 0.006 * p,
            h2,
            1.0,
            0.1,
            |x| k * (0.1 + 0.8 * x),
        );
    }
    if !h.hit.blocked {
        shards(
            l,
            v,
            at,
            h.hit.dir,
            (8.0 + 26.0 * p) as u32,
            a,
            1.0 + 2.0 * p,
            HUES[foe][0],
            seed,
        );
    }
}

/// Bits of broken tube: slivers and short bent pieces.
#[allow(clippy::too_many_arguments)]
fn shards(
    l: &mut Layers,
    v: &View,
    at: Vec3,
    dir: Vec3,
    n: u32,
    a: f32,
    power: f32,
    h: Hue,
    seed: u32,
) {
    for i in 0..n {
        let q = seed + 3000 + i * 7;
        let life = 0.7 + 0.6 * hash(q);
        if !(0.0..life).contains(&a) {
            continue;
        }
        let ang = hash(q + 1) * std::f32::consts::TAU;
        let d = (vec3(ang.cos(), ang.sin() + 0.35, hash(q + 2) - 0.4) + dir * 0.9)
            .normalize_or(Vec3::Y);
        let sp = power * (0.8 + 2.4 * hash(q + 3));
        let mut p = at + d * (0.15 + sp * a) - Vec3::Y * (4.9 * a * a);
        let lies = p.y < 0.02 && at.x.abs() < EDGE && at.y > -0.1 && p.x.abs() < EDGE;
        if lies {
            p.y = 0.02;
        }
        let size = (0.025 + 0.06 * hash(q + 4)) * (1.0 - smooth(life * 0.7, life, a));
        let turn = if lies {
            0.2
        } else {
            a * (6.0 + 14.0 * hash(q + 5))
        } + ang;
        let u = vec3(turn.cos(), turn.sin(), 0.3) * size;
        let w = vec3(
            -turn.sin(),
            turn.cos() * (turn * 0.7).cos(),
            (turn * 0.7).sin(),
        ) * size
            * 0.35;
        let ember = if hash(q + 6) < 0.4 {
            (0.9 - a * 2.0).max(0.0)
        } else {
            0.0
        };
        if i % 3 == 0 {
            tube(
                &mut l.glass.tris,
                &[p - u, p + w * 0.8, p + u],
                0.011,
                h,
                GLASS,
                v,
                |_| ember,
            );
        } else {
            l.glass.tris.quad(
                [p - u, p - w, p + u * 1.3, p + w],
                super::glass::tint(h, ember),
            );
            let k = l.glass.tris.uv.len();
            for uv in &mut l.glass.tris.uv[k - 4..] {
                *uv = godot::builtin::Vector2::new(0.0, GLASS);
            }
        }
    }
}

/// The smash: an old casino front goes off, ring after ring, and dies the same way.
#[allow(clippy::too_many_arguments)]
fn casino(
    l: &mut Layers,
    v: &View,
    f: &Frame,
    h: &HitNow,
    ages: (f32, f32),
    gain: f32,
    calm: bool,
) {
    let at = h.hit.pos;
    let back = v.back();
    let far = at - back * 1.1;
    let (a, b) = (
        HUES[f.fighters[h.hit.attacker].who],
        HUES[f.fighters[h.hit.victim].who],
    );
    let red = [1.0, 0.05, 0.12];
    let t = ages.0;
    // in front, for the first pictures only
    let core = bent(
        &star(v, at + back * 0.6, 9, 0.30, 0.85, h.hit.dir, 0.5, 71),
        true,
        0.03,
    );
    piece(
        l,
        v,
        &core,
        0.034,
        mix(a[1], WHITE, 0.35),
        (t, f32::NAN),
        (0.0, 0.12),
        1,
        1.0 * gain,
    );
    let stars = [
        (0.62f32, 1.15f32, a[0], 0.03f32, 0.052f32, 11usize),
        (1.25, 2.05, a[1], 0.10, 0.050, 13),
        (2.35, 3.35, red, 0.18, 0.055, 16),
    ];
    for (i, (r0, r1, hue, on, r, n)) in stars.into_iter().enumerate() {
        let p = bent(
            &star(
                v,
                far - back * (0.15 * i as f32),
                n,
                r0,
                r1,
                h.hit.dir,
                0.35,
                72 + i as u32,
            ),
            true,
            0.07,
        );
        // while the world stands still the rings take turns
        let turn = !calm && t > 0.26 && ((t * 9.0) as usize + i).is_multiple_of(3);
        piece(
            l,
            v,
            &p,
            r,
            hue,
            if i == 2 { ages } else { (t, f32::NAN) },
            (on, 0.52 + 0.10 * i as f32),
            80 + i as u32,
            gain * if turn { 0.25 } else { 1.0 },
        );
    }
    for ring in 0..4usize {
        let n = 18 + ring * 6;
        let (r0, r1) = [(0.95, 1.30), (1.75, 2.45), (2.9, 3.9), (4.2, 5.6)][ring];
        for i in 0..n {
            let s = (900 + ring * 60 + i) as u32;
            let ang = (i as f32 + 0.5 * (ring % 2) as f32) / n as f32 * std::f32::consts::TAU;
            let d = v.right * ang.cos() + v.up * ang.sin();
            let long = 1.0 + 0.35 * d.dot(h.hit.dir).max(0.0);
            let hue = [a[1], a[0], b[0], a[1]][(i + ring) % 4];
            let chase = !calm && t > 0.24 && ((t * 16.0) as usize + n * 4 - i).is_multiple_of(4);
            let jag = hash(s) * 0.3;
            piece(
                l,
                v,
                &[far + d * (r0 * long), far + d * ((r1 - jag) * long)],
                0.036,
                hue,
                ages,
                (
                    0.06 + 0.055 * ring as f32 + 0.02 * hash(s + 1),
                    0.50 + 0.09 * ring as f32,
                ),
                s,
                gain * if chase { 0.25 } else { 0.95 },
            );
        }
        // bulbs between the rings
        for i in 0..n {
            let ang = (i as f32 + 0.5 * ((ring + 1) % 2) as f32) / n as f32 * std::f32::consts::TAU;
            let d = v.right * ang.cos() + v.up * ang.sin();
            let long = 1.0 + 0.35 * d.dot(h.hit.dir).max(0.0);
            let on = 0.08 + 0.055 * ring as f32;
            if t > on && ages.1 < 0.12 {
                let run = ((t * 20.0) as usize + i).is_multiple_of(3);
                bulb(
                    &mut l.glass.tris,
                    far + d * (r1 * 1.06 * long),
                    0.055,
                    [1.0, 0.62, 0.22],
                    if run { 1.1 * gain } else { 0.15 },
                );
            }
        }
    }
    // arrows after the one who flies
    let d = (h.hit.dir - back * h.hit.dir.dot(back)).normalize_or(Vec3::Y);
    let s = d.cross(back).normalize();
    for i in 0..7usize {
        let c = at + d * (1.5 + 0.85 * i as f32) - back * 0.5;
        let w = 0.55 + 0.06 * i as f32;
        let q = bent(
            &[
                c - d * w * 0.6 + s * w,
                c + d * 0.15,
                c - d * w * 0.6 - s * w,
            ],
            false,
            0.05,
        );
        let run = 0.30 + 0.05 * i as f32;
        piece(
            l,
            v,
            &q,
            0.045,
            if i % 2 == 0 { b[0] } else { b[1] },
            ages,
            (run, 0.72 + 0.05 * i as f32),
            400 + i as u32,
            gain,
        );
    }
}

/// The transformation: the lines step out of him and stand round him as a sign three times his weight.
#[allow(clippy::too_many_arguments)]
pub fn giant(
    l: &mut Layers,
    v: &View,
    show: &Show,
    cast: &Cast,
    f: &Frame,
    i: usize,
    sign: &Sign,
    calm: bool,
) -> f32 {
    let (c0, c1) = (show.fight.change.0, show.fight.charge.1);
    let t = f.action_t;
    let b = &f.fighters[i];
    let grown = b.change;
    if t < c0 || grown <= 0.0 {
        return 0.0;
    }
    let end = c1 + 0.05;
    let gone = (t - end) / 0.16;
    if gone >= 1.0 {
        return 0.0;
    }
    // new drawings eight times a second, as a sign has them; the one before is still warm
    let real = f.t;
    let fps = 8.0;
    let beat = (real * fps).floor();
    let mut sum = 0.0;
    for old in [1, 0] {
        let at = (beat - old as f32) / fps;
        let q = show.body(i, at.max(show.fight.clock.real(c0)), Sampling::default());
        let d = sign.draw(cast, &q, v.eye);
        for (j, p) in d.iter().enumerate() {
            let line = &sign.lines[j];
            let s = j as u32 * 5 + 1;
            // one after the other they let go of him
            let x = ((grown - 0.05 - 0.45 * line.order) / 0.32).clamp(0.0, 1.0);
            if x <= 0.0 {
                continue;
            }
            let out = 1.0 - (-5.0 * x).exp() * (x * 7.5).cos();
            let size = lerp(1.0, 1.58 + 0.65 * b.charge, out) + 0.9 * gone.max(0.0);
            let o = q.root - vec3(0.0, 0.0, 0.0);
            let w = |k: Vec3| o + (k - o) * size - v.back() * (0.25 + (1.1 + 1.2 * b.charge) * out);
            let p: Vec<Vec3> = p.iter().map(|k| w(*k)).collect();
            let h = hash(s * 3 + (real * 26.0) as u32);
            let steady = 0.72 + 0.28 * smooth(0.5, 1.0, x);
            let mut lit = if h < steady { 0.95 } else { 0.22 };
            if calm {
                lit = 0.75;
            }
            // rows take turns while he loads
            let turn = b.charge > 0.05 && (beat as usize + j).is_multiple_of(4);
            if turn {
                lit *= 0.4;
            }
            lit *= 1.0 - gone.max(0.0);
            let gas = if b.charge > 0.05 {
                (line.gas + (beat as usize / 2)) % 2
            } else {
                line.gas
            };
            if old == 1 {
                // still warm in the eye, no longer in the glass
                air(l, v).band(&p, line.r * 1.3, HUES[b.who][gas], 1.0, 0.0, |_| lit * 0.16);
                continue;
            }
            // arcs still hold it to him while it steps out
            let m = d[j].len() / 2;
            if !calm && x < 0.9 && hash(s * 5 + (real * 20.0) as u32) < 0.30 {
                bolt(
                    l,
                    v,
                    d[j][m],
                    p[m],
                    s + (real * 20.0) as u32,
                    HUES[b.who][1],
                    0.8,
                );
            }
            // dark gaps run along the tubes
            let r = line.r * (1.0 + 0.5 * out);
            let run = |t: f32| {
                if !calm && (t * 1.6 - real * 2.6 + j as f32 * 0.37).rem_euclid(1.0) < 0.16 {
                    lit * 0.15
                } else {
                    lit
                }
            };
            tube(&mut l.glass.tris, &p, r, HUES[b.who][gas], GLASS, v, run);
            air(l, v).band(&p, r * 7.0, HUES[b.who][gas], 0.0, 0.05, |t| run(t) * 0.45);
            sum += lit;
        }
    }
    // rings run out over the slab while he changes
    if b.change < 1.0 {
        for k in 0..4 {
            let x = (b.change - 0.12 - 0.2 * k as f32) / 0.42;
            if !(0.0..1.0).contains(&x) {
                continue;
            }
            let r = 0.5 + 3.6 * (1.0 - (1.0 - x) * (1.0 - x));
            let p: Vec<Vec3> = (0..=30)
                .map(|i| {
                    let a = (i as f32 * 11.6).to_radians();
                    vec3(b.root.x + a.cos() * r, 0.04, a.sin() * (r * 0.42).min(1.5))
                })
                .collect();
            neon(
                l,
                v,
                &p,
                0.02,
                HUES[b.who][k % 2],
                (1.0 - x) * if calm { 0.5 } else { 0.95 },
            );
        }
    }
    sum / sign.lines.len() as f32
}

/// Rays that run inwards to the fist while he loads.
pub fn charge(l: &mut Layers, v: &View, f: &Frame, i: usize, fist: Vec3) {
    let b = &f.fighters[i];
    if b.charge <= 0.0 {
        return;
    }
    let at = fist - v.back() * 0.7;
    let run = f.t * (5.0 + 9.0 * b.charge);
    for ring in 0..5usize {
        let k = (run - ring as f32 / 5.0 * 1.0).fract();
        let on = (1.0 - (k * 2.2).min(1.0)) * (0.25 + 0.75 * b.charge);
        let r = 0.55 + 0.42 * (4 - ring) as f32;
        if on < 0.03 {
            continue;
        }
        let n = 10 + 2 * ring;
        for j in 0..n {
            let a = (j as f32 + 0.5 * (ring % 2) as f32) / n as f32 * std::f32::consts::TAU + 0.2;
            let d = v.right * a.cos() + v.up * a.sin();
            neon(
                l,
                v,
                &[at + d * r, at + d * (r + 0.26)],
                0.018,
                HUES[b.who][(j + ring) % 2],
                on * 0.9,
            );
        }
    }
    // arcs jump from him to the slab
    for k in 0..3u32 {
        let n = (f.t * 15.0) as u32 * 3 + k;
        if hash(n) > 0.35 + 0.5 * b.charge {
            continue;
        }
        let a = fist + vec3(0.3 * (hash(n + 1) - 0.5), 0.2, 0.2);
        let e = vec3(
            b.root.x + 4.4 * (hash(n + 2) - 0.5),
            0.02,
            0.6 * hash(n + 3),
        );
        bolt(l, v, a, e, n, HUES[b.who][1], 0.9);
    }
}

fn bolt(l: &mut Layers, v: &View, a: Vec3, b: Vec3, seed: u32, h: Hue, k: f32) {
    let n = 9;
    let d = a.distance(b);
    let p: Vec<Vec3> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let w = d * 0.11 * (4.0 * t * (1.0 - t)).sqrt();
            let s = seed * 31 + i as u32 * 2;
            a.lerp(b, t) + (v.right * (hash(s) - 0.5) + v.up * (hash(s + 1) - 0.5)) * w * 2.0
        })
        .collect();
    air(l, v).band(&p, 0.012, mix(h, WHITE, 0.6), 1.0, 0.1, |_| k);
    air(l, v).band(&p, 0.10, h, 0.0, 0.1, |_| k * 0.8);
}

/// The border takes somebody: his own sign lights up there, large, and goes out line by line.
#[allow(clippy::too_many_arguments)]
pub fn blast(
    l: &mut Layers,
    v: &View,
    show: &Show,
    cast: &Cast,
    at: Vec3,
    age: f32,
    sign: &Sign,
    scale: f32,
    calm: bool,
) {
    let gain = if calm { 0.6 } else { 1.0 };
    let r = 1.0 * scale;
    let hue = HUES[0];
    let ages = (age, age - 1.05);
    for (i, (r0, r1, on, h)) in [(1.0f32, 1.7f32, 0.0f32, hue[0]), (1.9, 2.6, 0.10, hue[1])]
        .into_iter()
        .enumerate()
    {
        let p = bent(
            &star(
                v,
                at - v.back() * 0.5,
                12 + 3 * i,
                r0 * r,
                r1 * r,
                Vec3::Y,
                0.0,
                33 + i as u32,
            ),
            true,
            0.06 * scale,
        );
        piece(
            l,
            v,
            &p,
            0.035 * scale,
            h,
            ages,
            (on, 0.42 + 0.14 * i as f32),
            60 + i as u32,
            gain,
        );
    }
    for i in 0..26u32 {
        let a = i as f32 / 26.0 * std::f32::consts::TAU;
        let d = v.right * a.cos() + v.up * a.sin();
        piece(
            l,
            v,
            &[at + d * r * 2.75, at + d * r * (3.1 + 0.8 * hash(i))],
            0.03 * scale,
            if i % 2 == 0 { hue[0] } else { WHITE },
            ages,
            (0.16 + 0.012 * (i % 3) as f32, 0.40),
            100 + i,
            gain * 0.9,
        );
    }
    // the last pose he had
    let b = show.body(
        0,
        show.fight.clock.real(show.fight.ko.0) - 0.02,
        Sampling::default(),
    );
    let d = sign.draw(cast, &b, v.eye);
    let mid = b.root + Vec3::Y * 1.1;
    for (j, p) in d.iter().enumerate() {
        let line = &sign.lines[j];
        let q: Vec<Vec3> = p.iter().map(|x| at + (*x - mid) * (1.15 * scale)).collect();
        let off = 0.62 + 0.75 * hash(j as u32 * 3 + 2);
        piece(
            l,
            v,
            &q,
            line.r * 1.5 * scale,
            hue[line.gas],
            ages,
            (0.05 + 0.10 * line.order, off),
            200 + j as u32,
            gain,
        );
    }
}

pub fn motes(l: &mut Layers, v: &View, f: &Frame) {
    for m in &f.motes {
        let h = match m.from {
            Some(k) => HUES[f.fighters[k].who][(m.id % 3 == 0) as usize],
            None => [1.0, 0.80, 0.56],
        };
        // a short bent piece of tube, turning
        let s = m.size * 1.15;
        let a = f.action_t * (1.5 + 3.0 * hash(m.id)) + m.id as f32;
        let (u, w) = (
            v.right * a.cos() + v.up * a.sin(),
            v.up * a.cos() - v.right * a.sin(),
        );
        let open = 1.0 - m.pull;
        let along = m.vel.normalize_or(u);
        let p: Vec<Vec3> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0 * 2.0 - 1.0;
                let bow = match m.id % 3 {
                    0 => (1.0 - t * t) * 0.9,
                    1 => (t * 3.6).sin() * 0.55,
                    _ => (t.abs() - 0.5) * 1.1,
                };
                m.pos + (u * t * 1.25 + w * bow) * s * open + along * (t * m.pull * 0.45)
            })
            .collect();
        let p = curve(&p, 2);
        let buzz = 0.9 + 0.15 * hash(m.id + (f.t * 30.0) as u32);
        neon(
            l,
            v,
            &p,
            (0.012 + 0.10 * m.size) * (1.0 - 0.4 * m.pull),
            h,
            1.05 * buzz,
        );
        air(l, v).glow(m.pos, s * 3.0, h, 0.13);
    }
}

pub fn dust(l: &mut Layers, v: &View, f: &Frame) {
    let mut puffs = vec![];
    for (e, age) in &f.events {
        let (n, s, w) = match e.kind {
            "land" | "slam" => (12, 0.65, 1.0),
            "skid" => (9, 0.45, 0.7),
            "dash" => (8, 0.45, 0.6),
            "jump" => (6, 0.4, 0.5),
            "step" if e.power > 0.3 => (3, 0.25, 0.3),
            _ => continue,
        };
        if e.at.y > 1.4 && e.kind != "slam" {
            continue;
        }
        let life = 0.8;
        let k = age / life;
        for i in 0..n {
            let q = (e.t * 997.0) as u32 + i * 9;
            let side = if e.kind == "dash" || e.kind == "skid" {
                hash(q) * 0.8 - 0.4
            } else {
                hash(q) * 2.0 - 1.0
            };
            let go = 1.0 - (1.0 - k).powi(3);
            let p = vec3(
                e.at.x + side * (0.3 + 1.7 * w * e.power * go),
                0.06 + (0.12 + 0.75 * hash(q + 1) * w * e.power) * go,
                0.5 - 1.0 * hash(q + 2),
            );
            puffs.push((
                p,
                s * (0.35 + 0.9 * go) * (0.6 + 0.7 * hash(q + 3)),
                k,
                0.42 * (1.0 - k) * smooth(0.0, 0.05, k),
                q,
            ));
        }
    }
    puffs.sort_by(|a, b| a.0.z.total_cmp(&b.0.z));
    for (p, r, k, a, q) in puffs {
        l.puff.tris.sprite(
            p,
            v.right,
            v.up,
            r,
            Color::from_rgba(hash(q), hash(q + 1), k, a),
        );
    }
    // specks that hang in the air
    for i in 0..70u32 {
        let (a, b, c) = (hash(i + 1), hash(i + 101), hash(i + 201));
        let x = (a * 24.0 + f.t * (0.10 + 0.16 * b)).rem_euclid(24.0) - 12.0;
        let y = (c * 9.0 + 0.4 * (f.t * 0.5 + a * 9.0).sin() + f.t * 0.05).rem_euclid(9.0) - 1.0;
        let p = vec3(x, y, 1.8 - 5.0 * b);
        let near = f
            .fighters
            .iter()
            .map(|q| (1.0 - q.root.distance(p) / 4.0).max(0.0) * q.fill.min(1.0))
            .fold(0.0, f32::max);
        air(l, v).glow(p, 0.014 + 0.016 * c, [0.55, 0.55, 0.85], 0.14 + 0.5 * near);
    }
}
