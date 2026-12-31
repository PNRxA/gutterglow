//! What the camera is: an eye, a point it looks at, an opening angle.
use crate::fight::{Fight, Focus};
use crate::show::RATE;
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub pos: Vec3,
    pub at: Vec3,
    /// height of the picture, degrees
    pub fov: f32,
    /// degrees
    pub roll: f32,
}

impl Eye {
    /// Right and up of the picture, in the world.
    pub fn axes(&self) -> (Vec3, Vec3) {
        let d = (self.at - self.pos).normalize();
        let up = glam::Quat::from_axis_angle(d, self.roll.to_radians()) * Vec3::Y;
        let right = d.cross(up).normalize();
        (right, right.cross(d))
    }
    pub fn matrix(&self, aspect: f32) -> Mat4 {
        let up =
            glam::Quat::from_axis_angle((self.at - self.pos).normalize(), self.roll.to_radians())
                * Vec3::Y;
        Mat4::perspective_rh(self.fov.to_radians(), aspect, 0.1, 400.0)
            * Mat4::look_at_rh(self.pos, self.at, up)
    }
    /// Size of one metre at distance one, in half pictures.
    pub fn scale(&self) -> f32 {
        1.0 / (self.fov.to_radians() * 0.5).tan()
    }
    /// Looks at `at` from the front, `h` metres high in the picture; `turn` degrees round it.
    pub fn front(at: Vec3, h: f32, turn: f32) -> Self {
        let fov = 24.0f32;
        let d = h * 0.5 / (fov.to_radians() * 0.5).tan();
        let a = turn.to_radians();
        Self {
            pos: at + Vec3::new(a.sin() * d, d * 0.06, a.cos() * d),
            at,
            fov,
            roll: 0.0,
        }
    }
}

/// The film's camera, worked out in advance: frames both, lags softly, goes in for the big moments, shakes a little.
pub struct Lens {
    eyes: Vec<Eye>,
}

const FOV: f32 = 26.0;

impl Lens {
    pub fn film(fight: &Fight, mids: &[Vec<Vec3>; 2]) -> Self {
        let n = mids[0].len();
        let dt = 1.0 / RATE;
        // at.x, at.y, height, turn, roll
        let want = |i: usize| -> ([f32; 5], f32) {
            let t = i as f32 * dt;
            let (a, b) = (mids[0][i], mids[1][i]);
            // the one who has left the stage no longer counts
            let out = |p: Vec3| crate::ease::smooth(8.5, 12.0, p.x.abs());
            let (a, b) = (a.lerp(b, out(a)), b.lerp(a, out(b)));
            let mid = (a + b) * 0.5;
            let wide = (a.x - b.x).abs() + 3.9;
            let tall = (a.y - b.y).abs() + 3.1;
            let h = tall.max(wide * 9.0 / 16.0).clamp(4.0, 8.4);
            let y = (mid.y + 0.25).max(h * 0.5 - 1.15);
            let mut w = [mid.x, y, h, mid.x * -0.7, 0.0];
            let mut taken = 0.0f32;
            for s in &fight.shots {
                let (r0, r1) = (
                    fight.clock.real(s.t0.max(0.0)) + s.t0.min(0.0),
                    fight.clock.real(s.t1),
                );
                let k = crate::ease::smooth(r0 - s.blend, r0, t)
                    * (1.0 - crate::ease::smooth(r1, r1 + s.blend, t));
                taken = taken.max(k);
                if k > 0.0 {
                    let p = match s.on {
                        Focus::Fighter(f, o) => mids[f][i] + o,
                        Focus::Both(o) => (mids[0][i] + mids[1][i]) * 0.5 + o,
                        Focus::Place(p) => p,
                    };
                    let q = [p.x, p.y, s.height, s.turn, s.roll];
                    for j in 0..5 {
                        w[j] += (q[j] - w[j]) * k;
                    }
                }
            }
            (w, taken)
        };
        let mut x = want(0).0;
        let mut v = [0.0f32; 5];
        let mut eyes = Vec::with_capacity(n);
        let hits: Vec<(f32, crate::fight::Hit)> = fight
            .hits
            .iter()
            .map(|h| (fight.clock.real(h.t), *h))
            .collect();
        let ko = fight.clock.real(fight.ko.0);
        for i in 0..n {
            let t = i as f32 * dt;
            // a glance ahead makes up for part of the lag
            let (w, taken) = want((i + 9).min(n - 1));
            let om = [9.5, 11.0, 8.0, 5.0, 8.0];
            for j in 0..5 {
                v[j] += (om[j] * om[j] * (w[j] - x[j]) - 2.0 * om[j] * v[j]) * dt;
                x[j] += v[j] * dt;
            }
            // nobody who is still in the game leaves the picture
            for m in mids {
                let p = m[i];
                if p.x.abs() < 8.5 {
                    let need = ((p.x - x[0]).abs() + 1.1) * 2.0 * 9.0 / 16.0;
                    x[2] += (need - x[2]).max(0.0) * 0.12 * (1.0 - taken);
                }
            }
            let (mut zoom, mut kick, mut shake) = (1.0, Vec3::ZERO, 0.0f32);
            for (r, h) in &hits {
                let a = t - r;
                if a >= 0.0 && a < h.stop + 0.8 {
                    let big = ((h.power - 0.3) / 0.7).max(0.0);
                    let on = crate::ease::smooth(0.0, 0.035, a);
                    let off = (-(a - h.stop * 0.7).max(0.0) * 7.0).exp();
                    zoom -= 0.13 * big * on * off;
                    kick += h.dir * (0.16 * big * (-a * 9.0).exp() * (a * 24.0).cos());
                    shake += 0.075 * big * h.power * (-(a - h.stop * 0.5).max(0.0) * 8.0).exp();
                }
            }
            if t > ko {
                shake += 0.12 * (-(t - ko) * 6.0).exp();
            }
            if fight.charge.0 < fight.clock.action(t) && fight.clock.action(t) < fight.charge.1 {
                shake += 0.008;
            }
            // smooth noise at about 11 a second
            let ns = |s: f32| {
                let q = t * 11.0 + s * 17.0;
                let c = |k: f32| {
                    crate::ease::hash((k as i32 as u32).wrapping_add((s * 999.0) as u32)) * 2.0
                        - 1.0
                };
                let f = q.fract();
                c(q.floor()) + (c(q.floor() + 1.0) - c(q.floor())) * f * f * (3.0 - 2.0 * f)
            };
            let sh = Vec3::new(ns(1.0), ns(2.0), 0.0) * shake.min(0.14) * (x[2] / 6.0);
            let h = x[2] * zoom;
            let d = h * 0.5 / (FOV.to_radians() * 0.5).tan();
            let at = Vec3::new(x[0], x[1], 0.0) + kick + sh;
            let a = x[3].to_radians();
            eyes.push(Eye {
                pos: at + Vec3::new(a.sin() * d, d * 0.075, a.cos() * d),
                at,
                fov: FOV,
                roll: x[4] + ns(3.0) * shake * 6.0,
            });
        }
        Self { eyes }
    }

    pub fn at(&self, t: f32) -> Eye {
        let x = (t * RATE).clamp(0.0, (self.eyes.len() - 2) as f32);
        let (a, b, k) = (
            &self.eyes[x as usize],
            &self.eyes[x as usize + 1],
            x.fract(),
        );
        Eye {
            pos: a.pos.lerp(b.pos, k),
            at: a.at.lerp(b.at, k),
            fov: a.fov,
            roll: a.roll + (b.roll - a.roll) * k,
        }
    }
}
