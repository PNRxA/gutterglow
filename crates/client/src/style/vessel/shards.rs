//! Pieces of the glass: the same plates that the glass shader draws, cut out of the mesh.
use crate::kit::Tris;
use godot::builtin::Color;
use gutterglow_stage::ease::{hash, smooth};
use gutterglow_stage::mesh::Model;
use gutterglow_stage::show::Frame;
use gutterglow_stage::{Quat, Vec3, vec3};
use std::collections::BTreeMap;

/// as in glass.gdshader
const PLATE: f32 = 5.6;

fn pcg(c: [i32; 3]) -> [f32; 3] {
    let mut v = c.map(|x| {
        ((x + 1000) as u32)
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223)
    });
    let mix = |v: &mut [u32; 3]| {
        v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2]));
        v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0]));
        v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1]));
    };
    mix(&mut v);
    for x in &mut v {
        *x ^= *x >> 16;
    }
    mix(&mut v);
    v.map(|x| (x >> 8) as f32 / 16_777_216.0)
}

pub struct Plate {
    /// its random numbers; the shader opens the hole by the first
    pub id: [f32; 3],
    /// corners, three for each triangle
    pub tris: Vec<[u32; 3]>,
}

pub fn plates(m: &Model) -> Vec<Plate> {
    let mut all: BTreeMap<[i32; 3], Plate> = BTreeMap::new();
    for t in &m.tris {
        if m.a0[t[0] as usize][0] > 2.5 {
            continue;
        }
        let q = t
            .iter()
            .fold(Vec3::ZERO, |s, i| s + Vec3::from_array(m.pos[*i as usize]))
            / 3.0
            * PLATE;
        let c = [q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32];
        let mut best = (f32::MAX, c, [0.0; 3]);
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let k = [c[0] + x, c[1] + y, c[2] + z];
                    let h = pcg(k);
                    let p = vec3(k[0] as f32 + h[0], k[1] as f32 + h[1], k[2] as f32 + h[2]);
                    let d = p.distance_squared(q);
                    if d < best.0 {
                        best = (d, k, h);
                    }
                }
            }
        }
        all.entry(best.1)
            .or_insert_with(|| Plate {
                id: best.2,
                tris: vec![],
            })
            .tris
            .push(*t);
    }
    all.into_values().filter(|p| p.tris.len() > 3).collect()
}

struct Piece {
    mid: Vec3,
    n: Vec3,
    size: f32,
}
fn piece(p: &Plate, pos: &[Vec3], nrm: &[Vec3]) -> Piece {
    let (mut mid, mut n, mut k) = (Vec3::ZERO, Vec3::ZERO, 0.0);
    for i in p.tris.iter().flatten() {
        mid += pos[*i as usize];
        n += nrm[*i as usize];
        k += 1.0;
    }
    mid /= k;
    let size = p
        .tris
        .iter()
        .flatten()
        .map(|i| pos[*i as usize].distance(mid))
        .fold(0.01, f32::max);
    Piece {
        mid,
        n: n.normalize_or(Vec3::Y),
        size,
    }
}

/// Draws one plate moved, turned and scaled about its middle.
#[allow(clippy::too_many_arguments)]
fn draw(
    o: &mut Tris,
    p: &Plate,
    pos: &[Vec3],
    nrm: &[Vec3],
    c: &Piece,
    at: Vec3,
    q: Quat,
    s: f32,
    light: [f32; 3],
    heat: f32,
) {
    let seed = p.id[1];
    for t in &p.tris {
        let k: Vec<i32> = t
            .iter()
            .map(|i| {
                let v = pos[*i as usize] - c.mid;
                let e = v.length() / c.size;
                o.vertex(
                    at + q * v * s,
                    q * nrm[*i as usize],
                    Color::from_rgba(light[0], light[1], light[2], e),
                    (seed, heat),
                )
            })
            .collect();
        o.i.extend([k[0], k[2], k[1]]);
    }
}

/// Plates that the pressure has lifted off a body; `pos` and `nrm` in the world.
#[allow(clippy::too_many_arguments)]
pub fn lift(
    o: &mut Tris,
    plates: &[Plate],
    pos: &[Vec3],
    nrm: &[Vec3],
    share: f32,
    over: f32,
    t: f32,
    tint: [f32; 3],
) {
    for p in plates.iter().filter(|p| p.id[0] <= share) {
        let c = piece(p, pos, nrm);
        if c.size < 0.05 {
            continue;
        }
        // those that came first are farthest
        let k = smooth(0.0, 0.25, share - p.id[0]);
        let bob = 0.5 + 0.5 * (t * (5.0 + 5.0 * p.id[1]) + p.id[2] * 9.0).sin();
        let d = k * (0.05 + 0.20 * p.id[1]) * (0.6 + 0.6 * over) + 0.03 * bob * k;
        let ax = vec3(p.id[1] - 0.5, p.id[2] - 0.5, 0.3).normalize();
        let q = Quat::from_axis_angle(ax, k * (0.35 + 0.35 * bob) * (p.id[2] - 0.3) * 2.0);
        let l = tint.map(|x| (x * 0.8 + 0.12) * (0.8 + over));
        draw(
            o,
            p,
            pos,
            nrm,
            &c,
            c.mid + c.n * d + Vec3::Y * d * 0.35,
            q,
            0.92,
            l,
            0.2,
        );
    }
}

/// The end of a body: every plate flies, soon slowed by the air, turning.
pub fn shatter(
    o: &mut Tris,
    plates: &[Plate],
    pos: &[Vec3],
    nrm: &[Vec3],
    from: Vec3,
    a: f32,
    tint: [f32; 3],
) {
    let drag = 3.4;
    for (i, p) in plates.iter().enumerate() {
        let c = piece(p, pos, nrm);
        let r = |k: u32| hash(i as u32 * 7 + k + 40_000);
        let d = (c.mid - from).normalize_or(Vec3::Y);
        let v = (d + vec3(r(0) - 0.5, r(1) - 0.5, r(2) - 0.3)).normalize_or(Vec3::Y);
        let v = (v - Vec3::X * 0.35) * (6.0 + 34.0 * r(3));
        let at = c.mid + v * (1.0 - (-a * drag).exp()) / drag - Vec3::Y * (1.6 * a * a);
        let ax = vec3(r(4) - 0.5, r(5) - 0.5, r(6) - 0.5).normalize_or(Vec3::Y);
        let q = Quat::from_axis_angle(ax, (r(6) * 9.0 + 2.0) * (1.0 - (-a * 2.0).exp()) * 1.6);
        let k = (-a * 0.9).exp();
        let s = 1.0 + 3.6 * smooth(0.0, 0.16, a);
        draw(
            o,
            p,
            pos,
            nrm,
            &c,
            at,
            q,
            s,
            tint.map(|x| (x * 0.9 + 0.1) * k),
            (-a * 1.1).exp(),
        );
    }
}

/// A splinter: a thin broken plate with four or five uneven corners.
fn splinter(o: &mut Tris, at: Vec3, q: Quat, l: f32, w: f32, c: [f32; 3], seed: f32) {
    let r = |k: u32| hash((seed * 65_536.0) as u32 * 3 + k);
    let n = 4 + (r(0) * 2.0) as usize;
    let ring: Vec<Vec3> = (0..n)
        .map(|i| {
            let a = (i as f32 + 0.8 * r(i as u32 + 1)) / n as f32 * std::f32::consts::TAU;
            let k = 0.55 + 0.6 * r(i as u32 + 11);
            at + q * vec3(a.cos() * l * k, a.sin() * w * k * 1.6, 0.0)
        })
        .collect();
    let up = q * Vec3::Z;
    for s in [1.0, -1.0] {
        let m = o.vertex(
            at + up * (s * w * 0.14),
            up * s,
            Color::from_rgba(c[0], c[1], c[2], 0.3),
            (seed, 0.0),
        );
        let e: Vec<i32> = ring
            .iter()
            .map(|p| {
                let n = (up * s + (*p - at).normalize_or(up) * 0.5).normalize();
                o.vertex(*p, n, Color::from_rgba(c[0], c[1], c[2], 0.92), (seed, 0.0))
            })
            .collect();
        for i in 0..n {
            o.i.extend([m, e[i], e[(i + 1) % n]]);
        }
    }
}

/// Splinters of every blow, and those that rain down at the end.
pub fn splinters(o: &mut Tris, f: &Frame, tints: [[f32; 3]; 2], end: Option<f32>, around: f32) {
    for h in &f.hits {
        let pw = h.hit.power;
        let n = (6.0 + 60.0 * pw * pw) as u32;
        for i in 0..n {
            let r = |k: u32| hash((h.hit.t * 977.0) as u32 * 57 + i * 9 + k);
            let a = h.action_age + 0.012;
            let v = h.hit.dir * (2.0 + 9.0 * r(0) * pw)
                + vec3((r(1) - 0.5) * 10.0, r(2) * 7.0, (r(3) - 0.4) * 5.0) * (0.35 + pw * 0.8);
            let mut p = h.hit.pos + v * a - Vec3::Y * (7.0 * a * a);
            let mut spin = a;
            if p.y < 0.015 && p.x.abs() < 8.0 {
                // lies where it came down
                let q = v.y + (v.y * v.y + 28.0 * h.hit.pos.y).max(0.0).sqrt();
                let ta = q / 14.0;
                spin = ta;
                let s = (a - ta).max(0.0);
                p = h.hit.pos + v * (ta + 0.10 * (1.0 - (-s * 8.0).exp()));
                p.y = 0.015 + 0.25 * (s * 9.0).sin().max(0.0) * (-s * 7.0).exp();
            }
            let q = Quat::from_axis_angle(
                vec3(r(4) - 0.5, r(5) - 0.5, r(6) - 0.5).normalize_or(Vec3::Y),
                (6.0 + 30.0 * r(7)) * spin + r(8) * 6.0,
            );
            let out = 1.0 - smooth(1.0, 1.5, h.age);
            let l = (0.018 + 0.075 * r(3).powi(3)) * (0.7 + pw) * out;
            let t = tints[h.hit.victim];
            let g = (-a * 2.5).exp() * 1.2 * f.fighters[h.hit.victim].fill.min(1.0) + 0.05;
            splinter(o, p, q, l, l * (0.25 + 0.4 * r(5)), t.map(|x| x * g), r(6));
        }
    }
    // what is left of the loser comes down round the winner
    if let Some(a) = end {
        for i in 0..90u32 {
            let r = |k: u32| hash(i * 9 + k + 90_000);
            let start = 0.75 + 1.5 * r(0);
            let s = a - start;
            if s < 0.0 {
                continue;
            }
            let (x, z) = (around + (r(1) - 0.5) * 8.0, -2.6 + 3.8 * r(2));
            let fall = 5.0 * s;
            let y0 = 5.5;
            let ta = y0 / 5.0;
            let (y, spin) = if s < ta {
                (y0 - fall, s)
            } else {
                let b = s - ta;
                (
                    0.02 + 0.30 * r(3) * (b * 8.0).sin().max(0.0) * (-b * 5.0).exp(),
                    ta,
                )
            };
            let q = Quat::from_axis_angle(
                vec3(r(4) - 0.5, r(5) - 0.5, r(6) - 0.5).normalize_or(Vec3::Y),
                (2.0 + 5.0 * r(7)) * spin + r(8) * 6.0,
            );
            let l = 0.035 + 0.15 * r(3).powi(2);
            splinter(
                o,
                vec3(x + 0.25 * s.min(ta), y, z),
                q,
                l,
                l * 0.45,
                tints[0].map(|c| c * 0.42),
                r(6),
            );
        }
    }
}
