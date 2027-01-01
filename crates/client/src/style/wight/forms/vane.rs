//! Vane: the gallows. A heron on stilts, twice as tall as a person: one leg drawn up, the pole grown into a third one, the
//! sign a broken halo behind a head that hangs from a neck far too long. It sways too slowly; then it is somewhere else.
use super::*;

pub struct Gallows;

struct Stand {
    head: Vec3A,
    halo: Vec3A,
    spike: Vec3A,
}
/// Where the pole goes: through the halo down to the ground, or level and right through somebody.
fn stand(s: &State) -> Stand {
    let w = s.wight;
    let slow = (s.t * 1.15).sin();
    let sway = slow * 0.22 * s.held.min(1.0);
    let wind = s.on(0.02, 0.36) * (1.0 - s.on(0.80, 1.0));
    let head = v(
        0.66 + sway * 1.2 - 0.42 * wind,
        3.72 - 0.06 * slow.abs() - 0.28 * wind,
        0.06,
    );
    let up = Stand {
        head,
        halo: head + v(-0.05, 0.16, -0.30),
        spike: v(0.98, 0.0, 0.22),
    };
    // drawn back, level, then out in two frames
    let out = smooth(0.40, 0.47, s.act) * (1.0 - s.on(0.64, 0.84));
    let line = (s.aim - v(-0.9, 2.5, 0.1)).normalize_or(Vec3A::X);
    let near = v(0.35, 2.42, 0.18);
    let halo = v(-1.35, 2.80, 0.1) - line * 0.25 * s.on(0.2, 0.4) * (1.0 - out);
    let tip = near.lerp(s.aim + line * 1.15, out) + v(0.0, 0.0, 0.05);
    Stand {
        head,
        halo: up.halo.lerp(halo, wind),
        spike: (up.spike + v(0.0, 2.0 * wind * (1.0 - wind), 0.0)).lerp(tip, wind),
    }
    .rise(w)
}
impl Stand {
    fn rise(self, _w: f32) -> Self {
        self
    }
}

impl Form for Gallows {
    fn shape(&self, s: &State) -> Shape {
        Shape {
            arm: [1.2; 2],
            fore: [1.25; 2],
            finger: [2.2; 2],
            neck: 2.1,
            leg: 1.10,
            thin: 0.80,
            cloth: 1.4,
            strips: 1.9,
            claw: 0.8,
            ..Shape::default()
        }
        .part(s.over)
    }

    fn bones(&self, m: &Model, b: &mut Vec<Affine3A>, s: &State) {
        if s.wight < 0.01 {
            return;
        }
        let old = b.clone();
        let mut d = Doll::new(m, &old);
        let p = stand(s);
        let slow = (s.t * 1.15).sin();
        let sway = slow * 0.22 * s.held.min(1.0);
        let wind = s.on(0.02, 0.36) * (1.0 - s.on(0.80, 1.0));
        let x = |k: f32| sway * k - 0.30 * wind * k;
        let breath = 0.015 * (s.t * 2.0).sin();
        let hips = v(-0.08 + x(0.45), 2.26, 0.0);
        let neck = v(0.10 + x(0.85), 2.98 + breath, 0.0);
        d.trunk(
            [
                hips,
                hips + v(-0.05, 0.17, 0.0),
                v(-0.06 + x(0.7), 2.66, 0.0),
                neck,
                p.head,
            ],
            [v(1.0, 0.0, 0.5), v(1.0, -0.1, 0.35)],
            0.84,
            0.62,
        );
        // the head hangs from the neck and does not take its eyes off you; now and then it clicks over
        let look = if s.act > 0.02 && s.act < 0.9 {
            (s.aim - p.head).normalize_or(Vec3A::X)
        } else {
            v(0.62, -0.78, 0.30)
        };
        let tick = 26.0
            * smooth(0.5, 0.56, (s.t * 0.55).fract())
            * (1.0 - smooth(0.92, 0.97, (s.t * 0.55).fract()));
        let up = axis(look, tick + 5.0 * twitch(s.t, 71)) * v(0.5, 0.8, 0.0);
        d.head(p.head, look, up, 1.12);
        // pole
        let along = (p.halo - p.spike).normalize_or(Vec3A::Y);
        let i = d.i("weapon");
        d.b[i] = Affine3A {
            matrix3: frame(along, v(0.15, 0.0, 1.0)),
            translation: p.halo - along * 1.05,
        };
        // right arm grown to it, left one hanging to below the knee
        let hold = p.halo - along * (0.95 + 0.75 * wind);
        d.arm("r", hold, v(-0.6, 0.9, 0.5), [1.1, 1.2], 0.55);
        d.hand(
            "r",
            along * -0.3 + v(0.6, 0.3, 0.0),
            along,
            Grip {
                base: 70.0,
                hook: 60.0,
                fan: 4.0,
                long: 2.0,
                size: 1.0,
            },
        );
        let hang = v(0.34 + x(1.3), 1.42 + 0.03 * slow, -0.34).lerp(p.halo - along * 1.75, wind);
        d.arm("l", hang, v(-0.8, 0.35, -0.5), [1.5, 1.7], 0.50);
        d.hand(
            "l",
            v(0.18, -1.0, 0.0).lerp(v(0.8, 0.2, 0.0), wind),
            v(1.0, 0.1, 0.25),
            Grip {
                base: 8.0 + 6.0 * twitch(s.t, 5),
                hook: 34.0,
                fan: 8.0,
                long: 4.2,
                size: 1.12,
            },
        );
        // stands on one leg with the knee the wrong way, the other drawn up as herons do
        let lift = 1.0 - wind;
        d.leg(
            "l",
            v(0.02, 0.135, -0.13),
            v(-1.0, 0.0, -0.15),
            [2.05, 2.6],
            0.60,
            v(1.0, -0.38, 0.0),
            Vec3A::Y,
        );
        d.leg(
            "r",
            v(-0.34, 1.34 + 0.04 * slow, 0.14).lerp(v(-0.95, 0.135, 0.20), 1.0 - lift),
            v(1.0, 0.25, 0.25).lerp(v(-1.0, 0.0, 0.1), 1.0 - lift),
            [1.75, 2.0],
            0.60,
            v(0.35, -1.0, 0.0).lerp(v(1.0, -0.38, 0.0), 1.0 - lift),
            v(1.0, 0.3, 0.0).lerp(Vec3A::Y, 1.0 - lift),
        );
        d.done(b, s.wight);
    }

    fn grow(&self, m: &Model, skin: &Skin, s: &State, g: &mut Growth) {
        let w = s.wight;
        let p = stand(s);
        let Some(b) = &skin.body else { return };
        let at = |n: &str| b.bones[m.bone(n)].translation;
        // the pole below the sign's own end: twisted wire, sharpened
        let along = (p.halo - p.spike).normalize_or(Vec3A::Y);
        let pole = b.bones[m.bone("weapon")];
        let from = pole.transform_point3a(v(-0.70, 0.0, 0.0));
        let centre = pole.transform_point3a(v(1.05, 0.0, 0.0));
        let tip = from.lerp(p.spike, w);
        let long = from.distance(tip);
        let n = 30;
        for k in 0..3 {
            let q: Vec<Vec3A> = (0..=n)
                .map(|i| {
                    let u = i as f32 / n as f32;
                    let a = u * long * 5.0 + k as f32 * 2.1;
                    let r = 0.042 * (1.0 - u).max(0.0).powf(0.7);
                    from.lerp(tip, u)
                        + v(0.0, a.sin(), a.cos()) * r
                        + along.cross(Vec3A::Z) * (a.cos() * r)
                })
                .collect();
            g.tube(&q, &|u| 0.042 * (1.02 - u) + 0.006, 6, stuff::LIMB, 1.0);
        }
        // the way it has just come
        let shot = smooth(0.40, 0.44, s.act) * (1.0 - smooth(0.50, 0.56, s.act));
        if shot > 0.01 {
            for i in 0..9u32 {
                let o = v(0.0, hash(i) - 0.5, hash(i + 20) - 0.5) * 0.34;
                let (a, b) = (0.05 + 0.5 * hash(i + 40), 0.75 + 0.25 * hash(i + 60));
                let q: Vec<Vec3A> = (0..=8)
                    .map(|k| {
                        from.lerp(tip, a + (b - a) * k as f32 / 8.0)
                            + o * (1.0 - 0.6 * k as f32 / 8.0)
                    })
                    .collect();
                g.thread(&q, &|u| 0.012 * (u * 3.1).sin().max(0.0), 0.8 * shot);
            }
        }
        let run = (s.t * 1.7).fract();
        let drink = smooth(0.46, 0.52, s.act) * (1.0 - smooth(0.66, 0.74, s.act));
        g.thread(
            &[from, from.lerp(tip, 0.5), tip],
            &|u| 0.010 * (1.1 - u),
            0.5 * w + 0.4 * drink,
        );
        for i in 0..7 {
            // what it drinks runs up the pole
            let u = 1.0 - (run + i as f32 / 7.0).fract();
            let c = from.lerp(tip, u);
            let a = drink * 0.9;
            g.thread(
                &[c - along * 0.10, c, c + along * 0.10],
                &|u| 0.045 * (u * 3.1).sin(),
                a,
            );
        }
        // neck: the bones show as steps, two cords beside them
        let (n0, hd) = (at("neck"), at("head"));
        let side = (hd - n0).cross(Vec3A::Z).normalize_or(Vec3A::Y);
        for i in 0..11 {
            let u = (i as f32 + 0.5) / 11.0;
            let c = n0.lerp(hd, u) + side * (-0.05 * (u * 3.1).sin());
            let d = (hd - n0) * 0.030;
            g.tube(
                &[c - d, c - d * 0.5, c + d * 0.5, c + d],
                &|u| (0.030 + 0.016 * (1.0 - (u - 0.5).abs() * 2.0)) * w,
                7,
                stuff::BONE,
                0.7,
            );
            g.tube(
                &[c, c - side * -0.05 + d, c + side * 0.11 + d * 1.6],
                &|u| 0.014 * w * (1.05 - u),
                5,
                stuff::LIMB,
                0.8,
            );
        }
        // a broken halo: rays of bent tin round the sign
        let (hx, hy) = (v(1.0, 0.0, -0.25).normalize(), v(0.0, 1.0, 0.0));
        for i in 0..15u32 {
            if hash(i * 3 + 1) < 0.22 {
                continue;
            }
            let a = i as f32 / 15.0 * std::f32::consts::TAU
                + 0.10 * (s.t * 0.4).sin()
                + 0.05 * twitch(s.t, i + 300);
            let d = hx * a.cos() + hy * a.sin();
            let t = hx * -a.sin() + hy * a.cos();
            let r0 = 0.50;
            let r1 = r0 + (0.10 + 0.42 * hash(i * 7).powi(2)) * w;
            let bent = (hash(i * 11) - 0.5) * 0.46;
            let c = centre;
            g.tube(
                &[
                    c + d * r0,
                    c + d * (r0 + r1) * 0.5 + t * bent * 0.35,
                    c + d * r1 + t * bent,
                ],
                &|u| 0.032 * w * (1.06 - u),
                4,
                stuff::LIMB,
                1.0,
            );
        }
        // the ring itself, in four pieces that no longer meet
        for (i, (from, long)) in [(0.25f32, 1.25f32), (1.75, 0.85), (2.95, 1.45), (4.75, 1.05)]
            .into_iter()
            .enumerate()
        {
            let h = |k: u32| hash(i as u32 * 9 + k + 600) - 0.5;
            let arc: Vec<Vec3A> = (0..=18)
                .map(|k| {
                    let u = k as f32 / 18.0;
                    let b = from + long * u + 0.10 * (s.t * 0.4).sin();
                    centre
                        + (hx * b.cos() + hy * b.sin())
                            * (0.50
                                + 0.05 * h(1)
                                + 0.13 * (u - 0.5) * h(2)
                                + 0.012 * (u * 23.0).sin())
                        + Vec3A::Z * (0.10 * h(3) * (u - 0.5))
                })
                .collect();
            g.tube(
                &arc,
                &|u| {
                    (0.030 + 0.008 * (u * 31.0).sin())
                        * (1.0 - (2.0 * u - 1.0).powi(8)).max(0.15)
                        * w
                },
                6,
                stuff::LIMB,
                1.0,
            );
        }
        // scarf and coat: many strips that do not know about gravity
        let root = n0 + v(-0.03, -0.02, 0.0);
        let hips = at("pelvis");
        for i in 0..21u32 {
            let h = |k: u32| hash(i * 17 + k);
            let coat = i >= 13;
            let o = if coat {
                hips + v(0.10 * (h(1) - 0.7), 0.02, 0.18 * (h(2) - 0.5))
            } else {
                root + v(0.0, 0.08 * (h(1) - 0.5), 0.16 * (h(2) - 0.5))
            };
            let rise = if coat {
                -1.25 + 0.5 * h(3)
            } else {
                -0.55 + 1.35 * (i as f32 / 12.0)
            };
            let back = if coat { 0.12 + 0.75 * h(4) } else { 1.0 };
            let dir = v(-back, rise, 0.35 * (h(5) - 0.5)).normalize();
            let long = (if coat {
                1.0 + 0.9 * h(6)
            } else {
                1.9 + 1.7 * h(6)
            }) * w;
            let n = 22;
            let q: Vec<Vec3A> = (0..=n)
                .map(|k| {
                    let u = k as f32 / n as f32;
                    let a = s.t * (0.75 + 0.3 * h(7)) - u * (3.6 + 1.5 * h(8)) + h(9) * 6.0;
                    let up = dir.cross(Vec3A::Z).normalize_or(Vec3A::Y);
                    o + dir * (long * u)
                        + up * (a.sin() * 0.26 * u * long)
                        + v(0.0, 0.0, (a * 0.8).cos() * 0.16 * u)
                        + v(0.0, 0.22 * u * u * long * if coat { 0.3 } else { 1.0 }, 0.0)
                })
                .collect();
            let wide = (0.030 + 0.045 * h(10) * h(10)) * w;
            let t = s.t;
            g.strip(
                &q,
                &|u| {
                    let a = 0.9 * (t * 0.7 + u * 4.0 + h(11) * 6.0).sin();
                    dir.cross(Vec3A::Z).normalize_or(Vec3A::Y) * a.cos() + Vec3A::Z * a.sin()
                },
                &|u| wide * (0.55 + 1.3 * (u * 2.4).sin().max(0.0)) * (1.02 - u).powf(0.6),
                0.8,
            );
            if i % 2 == 0 {
                g.thread(&q, &|u| 0.008 * (1.1 - u), 0.55 * w);
            }
        }
    }
    fn loose(&self) -> f32 {
        0.25
    }
}
