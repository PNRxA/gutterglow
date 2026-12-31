//! `neon`, "Dead neon": black figures that carry bent tubes. Light switches the drawing on, line after line.
mod fx;
mod glass;
mod sign;
mod stage;

use super::{Scene, Style, World};
use crate::kit::{Layer, col, shader, v3};
use fx::air;
use glass::{GLASS, Layers, View, fittings, tube};
use godot::builtin::{Color, PackedVector3Array, PackedVector4Array, Vector3, Vector4};
use godot::classes::environment::{BgMode, GlowBlendMode, ToneMapper};
use godot::classes::{Environment, Node3D, ShaderMaterial, WorldEnvironment};
use godot::meta::ToGodot;
use godot::obj::{Gd, NewAlloc, NewGd};
use gutterglow_stage::ease::{hash, smooth};
use gutterglow_stage::fight::Kind;
use gutterglow_stage::show::{Body, Cast, Frame, NAMES, Show};
use gutterglow_stage::{Vec3, vec3};
use sign::{Drawing, Sign, length};
use stage::Signs;

/// The two gases of each fighter, linear.
pub const HUES: [[[f32; 3]; 2]; 4] = [
    [[0.02, 0.72, 1.0], [0.40, 0.07, 1.0]],
    [[1.0, 0.115, 0.006], [1.0, 0.43, 0.025]],
    [[1.0, 0.045, 0.50], [1.0, 0.015, 0.05]],
    [[0.50, 1.0, 0.02], [0.0, 0.80, 0.50]],
];
pub const WHITE: [f32; 3] = [1.0, 0.93, 0.86];

/// Pieces of a drawing that light its own body, and those that light the slab.
const OWN: usize = 64;
const FLOOR: usize = 96;

#[derive(Default)]
pub struct Neon {
    /// for those who cannot take flashes: signs of blows are dimmer and do not take turns
    reduced_flash: bool,
    signs: Vec<Sign>,
    show: Option<Show>,
    layers: Option<Layers>,
    old: Option<Signs>,
    /// everything that knows time and the lamps
    mats: Vec<Gd<ShaderMaterial>>,
    slab: Option<Gd<ShaderMaterial>>,
}

fn full(root: &mut Gd<Node3D>, m: &Gd<ShaderMaterial>) {
    let mut l = Layer::new(root, m);
    let q = |x, y| vec3(x, y, 0.0);
    l.tris.quad(
        [q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0)],
        Color::WHITE,
    );
    l.flush();
    l.node.set_extra_cull_margin(16000.0);
}

impl Neon {
    pub fn calm() -> Self {
        Self {
            reduced_flash: true,
            ..Self::default()
        }
    }

    /// How brightly each line burns now, and how far the light has run along it.
    fn lights(&self, i: usize, b: &Body, f: &Frame) -> Vec<(f32, f32)> {
        let sign = &self.signs[b.who];
        // the share of light at the last sixtieths, newest first
        let past: Vec<f32> = match &self.show {
            Some(s) if i < 2 => (0..34)
                .map(|k| {
                    s.fill(i, s.fight.clock.action((f.t - k as f32 / 60.0).max(0.0)))
                        .0
                })
                .collect(),
            _ => vec![b.fill; 34],
        };
        let level = if self.show.is_some() && (past[0] - b.fill).abs() > 0.2 {
            b.fill
        } else {
            past[0]
        };
        let swing = f
            .ribbons
            .iter()
            .filter(|r| r.fighter == i)
            .filter_map(|r| r.points.last())
            .map(|p| 1.0 - p.2 / 0.14)
            .fold(0.0, f32::max);
        let buzz = |s: u32, hz: f32| hash(s * 977 + (f.t * hz) as u32);
        sign.lines
            .iter()
            .enumerate()
            .map(|(j, l)| {
                let s = (i * 100 + j) as u32;
                let over = ((b.fill - 1.0) / 0.3).clamp(0.0, 1.0);
                let (mut lit, mut run) = (0.0, 1.0);
                if l.remnant {
                    let low = 1.0 - smooth(0.02, 0.25, level);
                    let dip = if buzz(s, 13.0) < 0.10 * low {
                        0.35
                    } else {
                        1.0
                    };
                    lit = (0.95 - 0.25 * low) * dip;
                } else if level > l.order {
                    let age = past.iter().position(|p| *p <= l.order).unwrap_or(99) as f32 / 60.0;
                    lit = if age < 0.05 {
                        1.5
                    } else if age < 0.45 {
                        if buzz(s, 30.0) < 0.35 + 0.65 * age / 0.45 {
                            1.1
                        } else {
                            0.15
                        }
                    } else {
                        0.95 + 0.07 * buzz(s, 60.0)
                    };
                    run = (age / 0.09 + 0.25).min(1.0);
                    if over > 0.0 {
                        let k = buzz(s, 24.0);
                        lit *= 1.0 + 0.45 * over - if k < 0.18 * over { 0.8 } else { 0.0 };
                    }
                } else if let Some(k) = past.iter().position(|p| *p > l.order) {
                    // goes out with a few tries to come back
                    let age = k as f32 / 60.0;
                    if age < 0.36 {
                        lit = if buzz(s, 24.0) < 0.45 * (1.0 - age / 0.36) {
                            0.6
                        } else {
                            0.04
                        };
                    }
                }
                if b.hurt > 0.12 {
                    lit *= if buzz(s + 7, 26.0) < 0.55 * b.hurt.min(1.0) {
                        0.12
                    } else {
                        1.0 + 0.25 * b.hurt
                    };
                }
                if l.weapon && swing > 0.0 {
                    // a blow squeezes light even out of dead glass
                    lit = lit.max((swing * 1.6).min(1.0));
                }
                (lit * (1.0 + 0.12 * b.gulp), run)
            })
            .collect()
    }
}

/// Short straight pieces of the lines, as many as fit: ends, light, line.
fn pieces(
    sign: &Sign,
    d: &Drawing,
    lit: &[(f32, f32)],
    max: usize,
) -> Vec<(Vec3, Vec3, f32, usize)> {
    let all: f32 = d.iter().map(|p| length(p)).sum();
    let step = (all / (max as f32 - d.len() as f32 * 1.2).max(8.0)).max(0.12);
    let mut out = vec![];
    for (j, p) in d.iter().enumerate() {
        let n = (length(p) / step).ceil().max(1.0) as usize;
        let e = p.len() - 1;
        for k in 0..n {
            if out.len() < max && lit[j].0 > 0.02 {
                out.push((
                    p[e * k / n],
                    p[e * (k + 1) / n],
                    lit[j].0,
                    sign.lines[j].gas,
                ));
            }
        }
    }
    out
}

fn four(p: Vec3, w: f32) -> Vector4 {
    Vector4::new(p.x, p.y, p.z, w)
}

impl Style for Neon {
    fn material(&mut self, who: usize, _: &Cast) -> Gd<ShaderMaterial> {
        let m = shader(
            "neon/body",
            &[
                ("hue1", col(HUES[who][0]).to_variant()),
                ("hue2", col(HUES[who][1]).to_variant()),
            ],
        );
        self.mats.push(m.clone());
        m
    }

    fn setup(&mut self, w: &mut World) {
        let mut e = Environment::new_gd();
        e.set_background(BgMode::COLOR);
        e.set_bg_color(Color::from_rgb(0.02, 0.02, 0.05));
        e.set_tonemapper(ToneMapper::LINEAR);
        e.set_glow_enabled(true);
        e.set_glow_blend_mode(GlowBlendMode::ADDITIVE);
        e.set_glow_hdr_bleed_threshold(0.85);
        e.set_glow_intensity(0.42);
        e.set_glow_strength(1.0);
        e.set_glow_bloom(0.0);
        for (i, k) in [0.0, 0.6, 0.7, 0.75, 0.6, 0.25, 0.0].iter().enumerate() {
            e.set_glow_level(i as i32, *k);
        }
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&e);
        w.root.add_child(&we);

        let mut sky = shader("neon/sky", &[]);
        sky.set_render_priority(-100);
        full(w.root, &sky);
        self.mats.push(sky);
        if w.scene != Scene::Sheet {
            let fight = w.scene == Scene::Fight;
            let m = shader("neon/stage", &[]);
            let mut l = Layer::new(w.root, &m);
            stage::slab(&mut l.tris);
            stage::behind(&mut l.tris);
            if fight {
                stage::platforms(&mut l.tris);
                stage::before(&mut l.tris);
            }
            l.flush();
            l.node.set_extra_cull_margin(100.0);
            self.mats.push(m.clone());
            self.slab = Some(m);
            self.old = Some(Signs::new(fight));
        }
        self.signs = NAMES.iter().map(|n| Sign::load(n)).collect();
        if w.scene == Scene::Fight {
            self.show = Some(Show::new(w.cast));
        }
        let mut layer = |name: &str, order: i32| {
            let mut m = shader(name, &[]);
            m.set_render_priority(order);
            let mut l = Layer::new(w.root, &m);
            l.node.set_extra_cull_margin(16000.0);
            self.mats.push(m);
            l
        };
        self.layers = Some(Layers {
            glass: layer("neon/tube", 0),
            puff: layer("neon/puff", 3),
            air: layer("neon/air", 5),
        });
        let mut lens = shader("neon/lens", &[]);
        lens.set_render_priority(100);
        full(w.root, &lens);
        self.mats.push(lens);
    }

    fn frame(&mut self, w: &mut World, f: &Frame) {
        let (right, up) = f.eye.axes();
        let v = View {
            eye: f.eye.pos,
            right,
            up,
            px: 2.0 * (f.eye.fov.to_radians() * 0.5).tan() / w.size.1.max(1.0),
        };
        let Some(mut l) = self.layers.take() else {
            return;
        };
        let calm = self.reduced_flash;
        let mut lamps: Vec<(Vec3, f32, [f32; 3])> = vec![];
        let mut floor = vec![];
        let mut feet = vec![];
        for (i, b) in f.fighters.iter().enumerate() {
            if b.gone {
                continue;
            }
            for n in ["rtoe", "ltoe"] {
                let p = b
                    .world
                    .transform_point3a(b.bones[w.cast.models[b.who].bone(n)].translation);
                feet.push(four(p.into(), if b.who == 1 { 0.75 } else { 0.62 }));
            }
            let sign = &self.signs[b.who];
            let d = sign.draw(w.cast, b, v.eye);
            let lit = self.lights(i, b, f);
            let mut sum = (0.0, [0.0f32; 3]);
            let mut all = 0.0;
            for (j, p) in d.iter().enumerate() {
                let line = &sign.lines[j];
                let h = HUES[b.who][line.gas];
                let (k, run) = lit[j];
                let way = |t: f32| if t <= run { k } else { 0.0 };
                tube(&mut l.glass.tris, p, line.r, h, GLASS, &v, way);
                fittings(&mut l.glass.tris, p, line.r, (b.who * 40 + j) as u32, &v);
                if k > 0.02 {
                    air(&mut l, &v).band(p, line.r * 7.5, h, 0.0, 0.04, |t| way(t) * 0.42);
                }
                let len = length(p);
                all += len;
                sum.0 += len * k;
                for (a, h) in sum.1.iter_mut().zip(h) {
                    *a += h * len * k;
                }
            }
            let own = pieces(sign, &d, &lit, OWN);
            let mut a: Vec<Vector4> = own.iter().map(|p| four(p.0, p.2)).collect();
            let mut e: Vec<Vector4> = own.iter().map(|p| four(p.1, p.3 as f32)).collect();
            a.resize(OWN, Vector4::ZERO);
            e.resize(OWN, Vector4::ZERO);
            let m = &mut w.figures[i].material;
            m.set_shader_parameter("seg_a", &PackedVector4Array::from(a).to_variant());
            m.set_shader_parameter("seg_b", &PackedVector4Array::from(e).to_variant());
            m.set_shader_parameter("segs", &(own.len() as i32).to_variant());
            m.set_shader_parameter("gulp", &b.gulp.to_variant());
            let share = FLOOR / f.fighters.len().max(1);
            floor.extend(
                pieces(sign, &d, &lit, share)
                    .into_iter()
                    .map(|p| (p.0, p.1, p.2, HUES[b.who][p.3])),
            );
            let on = sum.0 / all.max(0.1);
            let hue = sum.1.map(|x| x / sum.0.max(0.01));
            let mid = b.root + Vec3::Y * 1.1;
            lamps.push((mid + v.back() * 0.3, on * 1.5, hue));
            // the hum: air that glows round a full one
            air(&mut l, &v).glow(mid - v.back() * 0.8, 1.7 + 0.5 * on, hue, 0.11 * on * on);
            if let Some(show) = &self.show {
                let bright: Vec<f32> = lit.iter().map(|x| x.0.min(1.2)).collect();
                fx::trails(&mut l, &v, show, w.cast, f, i, sign, &d, &bright);
                let g = fx::giant(&mut l, &v, show, w.cast, f, i, sign, calm);
                if g > 0.0 {
                    lamps.push((mid + vec3(0.0, 1.6, -0.6), 2.4 * g, HUES[b.who][1]));
                }
                let fist = b
                    .world
                    .transform_point3a(b.bones[w.cast.rigs[b.who].fist()].translation)
                    .into();
                fx::charge(&mut l, &v, f, i, fist);
            }
        }
        let mut calls = vec![];
        for h in &f.hits {
            fx::hit(&mut l, &v, f, h, calm);
            let long = if h.hit.kind == Kind::Smash {
                0.75
            } else {
                0.10 + h.hit.stop
            };
            let k = (1.0 - smooth(long * 0.5, long + 0.1, h.age)) * h.hit.power;
            if k > 0.0 {
                let who = f.fighters[h.hit.attacker].who;
                lamps.push((
                    h.hit.pos + v.back() * 0.6,
                    k * if calm { 1.2 } else { 2.6 },
                    HUES[who][usize::from(h.hit.kind == Kind::Smash)],
                ));
            }
            if h.hit.power >= 0.55 {
                let k = match h.hit.kind {
                    Kind::Smash => 1.0,
                    Kind::Clash => 0.75,
                    _ => 0.45 * h.hit.power,
                };
                calls.push((h.hit.pos, k, h.age));
            }
        }
        if let (Some((at, age)), Some(show)) = (f.blast, &self.show) {
            fx::blast(
                &mut l,
                &v,
                show,
                w.cast,
                at + vec3(-3.2, -0.6, 0.0),
                age,
                &self.signs[f.fighters[0].who],
                2.3,
                calm,
            );
            lamps.push((
                at,
                6.0 * (1.0 - smooth(0.4, 1.0, age)),
                HUES[f.fighters[0].who][0],
            ));
            calls.push((at, 0.8, age));
        }
        fx::motes(&mut l, &v, f);
        fx::dust(&mut l, &v, f);
        if let Some(s) = &self.old {
            let mut glow = vec![];
            s.draw(&mut l.glass.tris, &v, f.t, &calls, &mut glow);
            for (p, h, k) in glow {
                air(&mut l, &v).band(&p, 0.30, h, 0.0, 0.1, |_| k * 0.7);
            }
        }
        l.glass.flush();
        l.puff.flush();
        l.air.flush();
        self.layers = Some(l);

        lamps.sort_by(|a, b| b.1.total_cmp(&a.1));
        lamps.resize(8, (Vec3::ZERO, 0.0, [0.0; 3]));
        let lp = PackedVector4Array::from(lamps.iter().map(|x| four(x.0, x.1)).collect::<Vec<_>>())
            .to_variant();
        let lh = PackedVector3Array::from(lamps.iter().map(|x| col(x.2)).collect::<Vec<_>>())
            .to_variant();
        for m in &mut self.mats {
            m.set_shader_parameter("time", &f.t.to_variant());
            m.set_shader_parameter("lamp", &lp);
            m.set_shader_parameter("lamp_hue", &lh);
        }
        if let Some(m) = &mut self.slab {
            let n = floor.len().min(FLOOR);
            floor.resize(FLOOR, (Vec3::ZERO, Vec3::ZERO, 0.0, [0.0; 3]));
            let a: Vec<Vector4> = floor.iter().map(|p| four(p.0, p.2)).collect();
            let b: Vec<Vector4> = floor.iter().map(|p| four(p.1, 0.0)).collect();
            let h: Vec<Vector3> = floor.iter().map(|p| v3(Vec3::from(p.3))).collect();
            m.set_shader_parameter("seg_a", &PackedVector4Array::from(a).to_variant());
            m.set_shader_parameter("seg_b", &PackedVector4Array::from(b).to_variant());
            m.set_shader_parameter("seg_hue", &PackedVector3Array::from(h).to_variant());
            m.set_shader_parameter("segs", &(n as i32).to_variant());
            feet.resize(8, Vector4::ZERO);
            m.set_shader_parameter("foot", &PackedVector4Array::from(feet).to_variant());
        }
    }
}
