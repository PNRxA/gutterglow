//! Vessel: fighters of cracked black glass, their light a liquid in them. A wet night in a ship-breaking basin.
mod fluid;
mod shards;
mod stage;

use super::{Scene, Style, World};
use crate::kit::{Layer, Tris, col, shader, v3};
use fluid::{Fluid, MAP};
use godot::builtin::{
    Basis, Color, PackedByteArray, Transform3D, Vector2, Vector2i, Vector3, Vector4,
};
use godot::classes::environment::{BgMode, GlowBlendMode, ToneMapper};
use godot::classes::image::Format;
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::viewport::Msaa;
use godot::classes::{
    Camera3D, Environment, Image, ImageTexture, ImageTexture3D, ShaderMaterial, SubViewport,
    WorldEnvironment,
};
use godot::meta::ToGodot;
use godot::obj::{Gd, NewAlloc, NewGd};
use godot::prelude::{Array, PackedVector3Array, PackedVector4Array};
use gutterglow_stage::ease::{hash, smooth};
use gutterglow_stage::fight::Kind;
use gutterglow_stage::mesh::Model;
use gutterglow_stage::show::{Body, Cast, Frame, Sampling, Show};
use gutterglow_stage::{Vec3, vec3};
use shards::Plate;

/// what a camera sees: everything, only the main picture, only the liquid field
const ALL: u32 = 1;
const MAIN: u32 = 2;
const FIELD: u32 = 4;

#[derive(Default)]
struct Slosh {
    /// slope and wave height of the surface, 120 a second of video time
    now: Vec<[f32; 2]>,
}

#[derive(Default)]
pub struct Vessel {
    /// no quick changes of the whole picture's brightness
    pub reduced_flash: bool,
    noise: Option<Gd<ImageTexture3D>>,
    mats: Vec<Gd<ShaderMaterial>>,
    show: Option<Show>,
    slosh: [Slosh; 2],
    webs: [Vec<(f32, Vec3, Vec3, f32)>; 2],
    fluid: Option<Fluid>,
    plates: Vec<Vec<Plate>>,
    /// weight of every vertex when the level is looked for
    weight: Vec<Vec<f32>>,
    /// the loser at the moment he breaks, in the world
    broken: (Vec<Vec3>, Vec<Vec3>),
    deck: Option<Gd<ShaderMaterial>>,
    rain: Option<Gd<ShaderMaterial>>,
    skin: Option<Gd<ShaderMaterial>>,
    glass: Option<Layer>,
    field: Option<Layer>,
    spray: Option<Layer>,
    mirror: Option<(Gd<SubViewport>, Gd<Camera3D>)>,
    below: Option<(Gd<SubViewport>, Gd<Camera3D>)>,
    spilt: Option<Gd<ImageTexture>>,
}

/// Tiling noise, four different ones; each three octaves of gradient noise around 0.5.
fn noise() -> Gd<ImageTexture3D> {
    const N: usize = 64;
    let grad = |x: i32, y: i32, z: i32, s: u32| -> Vec3 {
        let i = (x as u32) + (y as u32) * 71 + (z as u32) * 5147 + s * 100_003;
        vec3(
            hash(i * 3) - 0.5,
            hash(i * 3 + 1) - 0.5,
            hash(i * 3 + 2) - 0.5,
        )
        .normalize_or(Vec3::X)
    };
    let one = |p: Vec3, per: i32, s: u32| -> f32 {
        let c = p.floor();
        let f = p - c;
        let w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
        let mut v = 0.0;
        for k in 0..8 {
            let o = vec3((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
            let q = c + o;
            let m = |x: f32| (x as i32).rem_euclid(per);
            let g = grad(m(q.x), m(q.y), m(q.z), s).dot(f - o);
            let l = |o: f32, w: f32| if o > 0.5 { w } else { 1.0 - w };
            v += g * l(o.x, w.x) * l(o.y, w.y) * l(o.z, w.z);
        }
        v
    };
    let mut level: Vec<[f32; 4]> = Vec::with_capacity(N * N * N);
    for z in 0..N {
        for y in 0..N {
            for x in 0..N {
                let p = vec3(x as f32, y as f32, z as f32) / N as f32;
                let v = std::array::from_fn(|c| {
                    let (mut v, mut a, mut per) = (0.0, 0.62, 4);
                    for o in 0..4u32 {
                        v += a * one(p * per as f32, per, c as u32 * 17 + o);
                        a *= 0.55;
                        per *= 2;
                    }
                    (0.5 + v * 0.85).clamp(0.0, 1.0)
                });
                level.push(v);
            }
        }
    }
    let mut images: Array<Gd<Image>> = Array::new();
    let mut n = N;
    loop {
        for z in 0..n {
            let b: Vec<u8> = level[z * n * n..(z + 1) * n * n]
                .iter()
                .flat_map(|v| v.map(|x| (x * 255.0 + 0.5) as u8))
                .collect();
            if let Some(i) = Image::create_from_data(
                n as i32,
                n as i32,
                false,
                Format::RGBA8,
                &PackedByteArray::from(&b[..]),
            ) {
                images.push(&i);
            }
        }
        if n == 1 {
            break;
        }
        let h = n / 2;
        let mut next = Vec::with_capacity(h * h * h);
        for z in 0..h {
            for y in 0..h {
                for x in 0..h {
                    let mut s = [0.0; 4];
                    for k in 0..8 {
                        let v = level[(z * 2 + (k >> 2)) * n * n
                            + (y * 2 + (k >> 1 & 1)) * n
                            + x * 2
                            + (k & 1)];
                        for c in 0..4 {
                            s[c] += v[c] / 8.0;
                        }
                    }
                    next.push(s);
                }
            }
        }
        level = next;
        n = h;
    }
    let mut t = ImageTexture3D::new_gd();
    t.create(Format::RGBA8, N as i32, N as i32, N as i32, true, &images);
    t
}

/// The second ink; one so near to the first that both together turn yellow is held back.
fn second(m: &Model) -> [f32; 3] {
    let near = m
        .color2
        .iter()
        .zip(m.color)
        .map(|(a, b)| (a - b).abs())
        .sum::<f32>()
        < 0.6;
    let k = if near { 0.40 } else { 1.0 };
    std::array::from_fn(|i| m.color[i] + (m.color2[i] - m.color[i]) * k)
}

fn v4(p: Vec3, w: f32) -> Vector4 {
    Vector4::new(p.x, p.y, p.z, w)
}

impl Vessel {
    pub fn calm() -> Self {
        Self {
            reduced_flash: true,
            ..Self::default()
        }
    }

    fn mat(&mut self, path: &str) -> Gd<ShaderMaterial> {
        let n = self.noise.get_or_insert_with(noise).clone();
        let m = shader(path, &[("noise", n.to_variant())]);
        self.mats.push(m.clone());
        m
    }

    /// Slosh of both, and where the blows have cracked the glass.
    fn rehearse(&mut self, cast: &Cast) {
        let show = Show::new(cast);
        let dt = 1.0 / 120.0;
        let n = (show.duration / dt) as usize + 2;
        for f in 0..2 {
            let (mut x, mut v, mut wave) = (0.0f32, 0.0f32, 0.0f32);
            let mut old = Vec3::ZERO;
            for i in 0..n {
                let t = i as f32 * dt;
                let run = (show.fight.clock.action(t + dt) - show.fight.clock.action(t)) / dt;
                let b = show.body(f, t, Sampling::default());
                // places are per video second; the liquid lives in action time but never quite stops
                let vel = b.vel / run.max(0.2);
                let a = ((vel - old) / dt).clamp_length_max(70.0);
                old = vel;
                let h = dt * run.max(0.25);
                let pull = (-a.x / 16.0).clamp(-1.4, 1.4);
                v += (130.0 * (pull - x) - 3.2 * v) * h;
                x += v * h;
                wave += (a.length() * 0.0016 - wave * 2.4) * h * 6.0 * 0.4;
                self.slosh[f]
                    .now
                    .push([x.clamp(-1.1, 1.1), wave.clamp(0.0, 0.05)]);
            }
            for h in show
                .fight
                .hits
                .iter()
                .filter(|h| h.victim == f && !h.blocked)
            {
                let b = show.body(f, show.fight.clock.real(h.t), Sampling::default());
                let (mut p, mut q) = (vec![], vec![]);
                cast.skin(&b, &mut p, &mut q);
                let at = b
                    .world
                    .inverse()
                    .transform_point3(h.pos + vec3(0.0, 0.0, 0.3));
                let m = &cast.models[f];
                let best = (0..p.len())
                    .filter(|i| m.a0[*i][0] < 1.5)
                    .min_by(|i, j| p[*i].distance(at).total_cmp(&p[*j].distance(at)));
                if let Some(i) = best {
                    self.webs[f].push((
                        h.t,
                        Vec3::from_array(m.pos[i]),
                        Vec3::from_array(m.nrm[i]),
                        0.20 + 0.34 * h.power,
                    ));
                }
            }
        }
        let b = show.body(
            0,
            show.fight.clock.real(show.fight.ko.0),
            Sampling::default(),
        );
        let (mut p, mut q) = (vec![], vec![]);
        cast.skin(&b, &mut p, &mut q);
        self.broken = (
            p.iter().map(|p| b.world.transform_point3(*p)).collect(),
            q.iter().map(|n| b.world.transform_vector3(*n)).collect(),
        );
        self.fluid = Some(Fluid::new(&show, cast));
        self.show = Some(show);
    }

    /// Height of the liquid: as much of the body lies under it as the fighter has light.
    fn level(&self, who: usize, b: &Body, pos: &[Vec3]) -> f32 {
        if b.fill <= 0.005 {
            return -99.0;
        }
        let w = &self.weight[who];
        let mut y: Vec<(f32, f32)> = (0..pos.len())
            .filter(|i| w[*i] > 0.0)
            .map(|i| (pos[i].y + b.root.y, w[i]))
            .collect();
        y.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let all: f32 = y.iter().map(|q| q.1).sum();
        if b.fill >= 0.999 {
            return y[y.len() - 1].0 + 0.05 + (b.fill - 1.0);
        }
        // feet are thin: give the first light more height so that it is seen
        let want = all * b.fill.powf(1.12);
        let mut s = 0.0;
        for (h, k) in &y {
            s += k;
            if s >= want {
                return *h;
            }
        }
        y[y.len() - 1].0
    }

    /// A sheet over the whole picture.
    fn cover(l: &mut Layer) {
        l.tris.quad(
            [
                vec3(-1.0, -1.0, 0.0),
                vec3(1.0, -1.0, 0.0),
                vec3(1.0, 1.0, 0.0),
                vec3(-1.0, 1.0, 0.0),
            ],
            Color::WHITE,
        );
        l.flush();
        l.node.set_extra_cull_margin(16000.0);
        l.node.set_layer_mask(MAIN);
    }

    fn view(w: &mut World, size: Vector2i, mask: u32) -> (Gd<SubViewport>, Gd<Camera3D>) {
        let mut v = SubViewport::new_alloc();
        v.set_size(size);
        v.set_update_mode(UpdateMode::ALWAYS);
        v.set_use_hdr_2d(true);
        v.set_msaa_3d(Msaa::DISABLED);
        w.root.add_child(&v);
        let mut c = Camera3D::new_alloc();
        c.set_near(0.1);
        c.set_far(400.0);
        c.set_cull_mask(mask);
        let mut e = Environment::new_gd();
        e.set_background(BgMode::COLOR);
        e.set_bg_color(Color::BLACK);
        e.set_tonemapper(ToneMapper::LINEAR);
        c.set_environment(&e);
        v.add_child(&c);
        c.make_current();
        (v, c)
    }

    fn lights(
        &self,
        w: &World,
        f: &Frame,
        wet: &[(Vec3, Vec3, f32)],
    ) -> (Vec<Vector4>, Vec<Vector3>) {
        let mut l: Vec<(f32, Vec3, f32, Vec3)> = vec![];
        let hue = |i: usize| Vec3::from_array(w.cast.models[f.fighters[i].who].color);
        for (i, b) in f.fighters.iter().enumerate().take(4) {
            if b.gone || b.fill < 0.01 {
                continue;
            }
            let (lo, hi, _) = wet[i];
            let p = (b.fill.min(1.0) * 1.5 + 2.6 * (b.fill - 1.0).max(0.0))
                * (1.0 + 0.7 * b.hurt + 0.4 * b.gulp + 0.4 * b.charge);
            l.push((p * 2.0, lo, 0.35, hue(i) * p));
            l.push((p, hi, 0.35, hue(i) * p * 0.9));
        }
        let calm = if self.reduced_flash { 0.35 } else { 1.0 };
        for h in &f.hits {
            let pw = h.hit.power;
            let k = (-(h.age - h.hit.stop * 0.8).max(0.0) * 14.0).exp()
                * smooth(0.0, 0.02, h.age + 0.008);
            if k < 0.02 {
                continue;
            }
            let c = if h.hit.blocked {
                Vec3::splat(0.5)
            } else {
                (hue(h.hit.victim) + 0.12) * (0.25 + f.fighters[h.hit.victim].fill.min(1.0))
            };
            let c = if h.hit.kind == Kind::Smash || h.hit.kind == Kind::Clash {
                c + hue(1)
            } else {
                c
            };
            l.push((
                9.0,
                h.hit.pos + vec3(0.0, 0.1, 0.5),
                0.3,
                c * (k * (0.8 + 7.0 * pw * pw) * calm),
            ));
        }
        if let Some((p, a)) = f.blast {
            l.push((99.0, p, 1.0, hue(0) * (260.0 * (-a * 2.6).exp() * calm)));
        }
        let mut m: Vec<_> = f.motes.iter().collect();
        m.sort_by(|a, b| b.size.total_cmp(&a.size));
        for m in m.iter().take(3) {
            let c = m.from.map_or(vec3(0.8, 1.0, 0.75), hue);
            l.push((0.1, m.pos, 0.1, c * m.size * 6.0));
        }
        l.sort_by(|a, b| b.0.total_cmp(&a.0));
        l.truncate(10);
        l.iter().map(|(_, p, s, c)| (v4(*p, *s), v3(*c))).unzip()
    }

    /// Water thrown up from the deck, rain bursting on shoulders, breath.
    fn water(&self, w: &World, f: &Frame, o: &mut Tris) {
        let (right, up) = f.eye.axes();
        for (e, a) in &f.events {
            let k = match e.kind {
                "land" | "slam" => 1.0,
                "skid" | "dash" => 0.7,
                "step" => 0.35,
                "smash" => 1.6,
                _ => continue,
            } * (0.35 + e.power);
            let foot = vec3(e.at.x, 0.02, 0.1);
            if e.at.x.abs() > 8.0 || e.at.y > 1.9 {
                continue;
            }
            for i in 0..(46.0 * k) as u32 {
                let r = |j: u32| hash(i * 7 + j + (e.t * 991.0) as u32 * 13);
                let th = r(0) * std::f32::consts::PI;
                let v = vec3(
                    th.cos() * (1.5 + 3.5 * r(1)),
                    th.sin() * 3.4 * r(2) + 0.4,
                    (r(3) - 0.4) * 2.5,
                ) * (0.5 + 0.6 * k);
                let p = foot + v * *a - Vec3::Y * 7.0 * a * a;
                if p.y < 0.0 {
                    continue;
                }
                let s = 0.007 + 0.017 * r(4) * r(4);
                let q = p - v * 0.010;
                let d = (p - q).normalize_or(up);
                let sd = d.cross(right.cross(up)) * s;
                let c = Color::from_rgba(0.0, r(5), 0.0, 0.75);
                o.quad(
                    [
                        q - d * s - sd,
                        p + d * s - sd,
                        p + d * s + sd,
                        q - d * s + sd,
                    ],
                    c,
                );
            }
            if k > 0.4 {
                for i in 0..5u32 {
                    let r = |j: u32| hash(i * 5 + j + (e.t * 577.0) as u32);
                    let x = (r(0) - 0.5) * 2.4 * (0.4 + a * 2.0);
                    let s = (0.25 + 0.5 * r(1) + a * 0.9) * k.sqrt();
                    let c = Color::from_rgba(1.0, r(2), 0.0, 0.30 * (1.0 - a / 0.8) * k.min(1.0));
                    o.sprite(foot + vec3(x, 0.12 + a * 0.4, 0.2), right, up, s, c);
                }
            }
        }
        // somebody is still cutting at the ship
        let torch = vec3(-3.2, 6.6, -34.9);
        let on = 0.65 + 0.35 * (f.t * 31.0).sin() * (f.t * 17.0).sin();
        o.sprite(
            torch,
            right,
            up,
            0.62,
            Color::from_rgba(0.5, 1.0, 0.0, 0.8 * on),
        );
        for i in 0..70u32 {
            let c = f.action_t * 0.55 + hash(i * 3 + 12_000);
            let r = |k: u32| hash(i * 7 + k + (c as u32) * 911 + 12_500);
            let u = c.fract() / 0.55;
            let v = vec3((r(0) - 0.6) * 5.0, 2.5 * r(1), 1.5 * r(2));
            let p = torch + v * u - Vec3::Y * (4.4 * u * u);
            let d = (v - Vec3::Y * (8.8 * u)) * 0.030;
            let w = d.normalize_or(up).cross(right.cross(up)) * 0.035;
            let c = Color::from_rgba(0.5, 0.0, 0.0, (1.0 - u / 1.82) * 0.9);
            o.quad([p - d - w, p + d - w, p + d + w, p - d + w], c);
        }
        // rain on whatever faces up
        for (i, (g, b)) in w.figures.iter().zip(&f.fighters).enumerate() {
            if b.gone || g.pos.is_empty() {
                continue;
            }
            for k in 0..70u32 {
                let clock = f.t * 7.0 + hash(k * 3 + i as u32 * 999) * 5.0;
                let a = clock.fract();
                let j = (hash(k * 31 + clock as u32 * 977 + i as u32) * g.pos.len() as f32)
                    as usize
                    % g.pos.len();
                if g.nrm[j].y < 0.55 {
                    continue;
                }
                let p = b.world.transform_point3(g.pos[j]);
                let n = b.world.transform_vector3(g.nrm[j]);
                for m in 0..4u32 {
                    let r = |q: u32| hash(k * 77 + m * 5 + q + clock as u32 * 13);
                    let v = n * 0.9 + vec3((r(0) - 0.5) * 1.5, 0.3 * r(1), (r(2) - 0.3) * 1.2);
                    let u = a / 7.0;
                    let q = p + v * u - Vec3::Y * 6.0 * u * u;
                    o.sprite(
                        q,
                        right,
                        up,
                        0.0065 + 0.004 * r(3),
                        Color::from_rgba(0.0, 0.0, 0.0, 0.8 * (1.0 - a)),
                    );
                }
            }
            // warmth of a full one makes the rain steam
            let hot = smooth(0.75, 1.2, b.fill);
            for k in 0..(hot * 14.0) as u32 {
                let r = |q: u32| hash(k * 11 + q + i as u32 * 300);
                let c = f.action_t * 0.55 + r(0);
                let u = c.fract();
                let q = b.root
                    + vec3(
                        (r(1) - 0.5) * 1.5 + 0.2 * (c * 3.0).sin(),
                        0.9 + 0.8 * r(2) + u * 1.6,
                        -0.35,
                    );
                o.sprite(
                    q,
                    right,
                    up,
                    0.35 + 0.6 * u,
                    Color::from_rgba(1.0, r(3), 0.0, 0.20 * hot * (u * 4.0).min(1.0) * (1.0 - u)),
                );
            }
        }
    }
}

impl Style for Vessel {
    fn material(&mut self, who: usize, cast: &Cast) -> Gd<ShaderMaterial> {
        let m = &cast.models[who];
        let mut g = self.mat("vessel/glass");
        g.set_shader_parameter("tint", &col(m.color).to_variant());
        g.set_shader_parameter("tint2", &col(second(m)).to_variant());
        g
    }

    fn setup(&mut self, w: &mut World) {
        let mut e = Environment::new_gd();
        e.set_background(BgMode::COLOR);
        e.set_bg_color(Color::from_rgb(0.03, 0.04, 0.045));
        e.set_tonemapper(ToneMapper::FILMIC);
        e.set_tonemap_exposure(1.0);
        e.set_tonemap_white(5.0);
        e.set_adjustment_enabled(true);
        e.set_adjustment_contrast(1.10);
        e.set_adjustment_saturation(1.12);
        e.set_glow_enabled(true);
        e.set_glow_blend_mode(GlowBlendMode::ADDITIVE);
        e.set_glow_intensity(0.42);
        e.set_glow_strength(1.0);
        e.set_glow_bloom(0.0);
        e.set_glow_hdr_bleed_threshold(0.9);
        for (i, v) in [0.5, 0.7, 0.6, 0.4, 0.25, 0.0, 0.0].iter().enumerate() {
            e.set_glow_level(i as i32, *v);
        }
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&e);
        w.root.add_child(&we);
        w.camera.set_cull_mask(ALL | MAIN);

        for m in &w.cast.models {
            let mut v = vec![0.0f32; m.pos.len()];
            for t in &m.tris {
                let p = t.map(|i| Vec3::from_array(m.pos[i as usize]));
                let a = (p[1] - p[0]).cross(p[2] - p[0]).length();
                for i in t.map(|i| i as usize) {
                    if m.a0[i][0] < 2.5 {
                        v[i] += a * m.a0[i][3].clamp(0.02, 0.3);
                    }
                }
            }
            self.weight.push(v);
            self.plates.push(shards::plates(m));
        }
        if w.scene == Scene::Fight {
            self.rehearse(w.cast);
        }

        let half = Vector2i::new((w.size.0 / 2.0) as i32, (w.size.1 / 2.0) as i32);
        if w.scene != Scene::Sheet {
            let m = self.mat("vessel/sky");
            let mut l = Layer::new(w.root, &m);
            stage::sky(&mut l.tris);
            l.flush();
            let m = self.mat("vessel/prop");
            let mut l = Layer::new(w.root, &m);
            l.tris = stage::props(w.scene == Scene::Fight).t;
            l.flush();
            let mut l = Layer::new(w.root, &m);
            l.tris = stage::front().t;
            l.flush();
            l.node.set_layer_mask(MAIN);
            let m = self.mat("vessel/mist");
            let mut l = Layer::new(w.root, &m);
            stage::mist(&mut l.tris);
            l.flush();
            l.node.set_layer_mask(MAIN);

            let mirror = Self::view(w, half, ALL);
            let mut m = self.mat("vessel/deck");
            if let Some(t) = mirror.0.get_texture() {
                m.set_shader_parameter("mirror", &t.to_variant());
            }
            let img = Image::create_empty(MAP.0 as i32, MAP.1 as i32, false, Format::RGB8);
            if let Some(t) = img.and_then(|i| ImageTexture::create_from_image(&i)) {
                m.set_shader_parameter("spilt", &t.to_variant());
                self.spilt = Some(t);
            }
            let mut l = Layer::new(w.root, &m);
            stage::deck(&mut l.tris);
            l.flush();
            l.node.set_layer_mask(MAIN);
            self.deck = Some(m);
            self.mirror = Some(mirror);

            let m = self.mat("vessel/rain");
            let mut l = Layer::new(w.root, &m);
            for i in 0..2600u32 {
                let r = |k: u32| hash(i * 4 + k + 5_000_000);
                let c = Color::from_rgba(r(0), r(1), r(2), r(3));
                l.tris.quad([Vec3::ZERO; 4], c);
            }
            l.flush();
            l.node.set_extra_cull_margin(16000.0);
            l.node.set_layer_mask(MAIN);
            self.rain = Some(m);

            let mut m = shader("vessel/dim", &[]);
            m.set_render_priority(5);
            Self::cover(&mut Layer::new(w.root, &m));
        }
        let m = self.mat("vessel/shard");
        self.glass = Some(Layer::new(w.root, &m));
        let mut m = self.mat("vessel/spray");
        m.set_render_priority(2);
        let mut l = Layer::new(w.root, &m);
        l.node.set_layer_mask(MAIN);
        self.spray = Some(l);
        if w.scene == Scene::Fight {
            let mut l = Layer::new(w.root, &shader("vessel/field", &[]));
            l.node.set_layer_mask(FIELD);
            l.node.set_extra_cull_margin(16000.0);
            self.field = Some(l);
            let below = Self::view(w, half, FIELD);
            let mut m = self.mat("vessel/fluid");
            m.set_render_priority(10);
            if let Some(t) = below.0.get_texture() {
                m.set_shader_parameter("field", &t.to_variant());
            }
            m.set_shader_parameter("px", &Vector2::new(w.size.0, w.size.1).to_variant());
            let mut l = Layer::new(w.root, &m);
            Self::cover(&mut l);
            self.skin = Some(m);
            self.below = Some(below);
        }
    }

    #[allow(clippy::too_many_lines)]
    fn frame(&mut self, w: &mut World, f: &Frame) {
        // ---- the liquid in each body
        let mut wet = vec![];
        for (i, b) in f.fighters.iter().enumerate() {
            let g = &w.figures[i];
            let who = b.who;
            let y = self.level(who, b, &g.pos);
            let (mut lo, mut hi, mut nl, mut nh) = (Vec3::ZERO, Vec3::ZERO, 0.0f32, 0.0f32);
            let (mut x0, mut x1) = (f32::MAX, f32::MIN);
            let cut = b.root.y + 0.75;
            for k in (0..g.pos.len()).step_by(5) {
                let v = self.weight[who][k];
                let p = b.world.transform_point3(g.pos[k]);
                if v <= 0.0 || p.y > y {
                    continue;
                }
                (x0, x1) = (x0.min(p.x), x1.max(p.x));
                if p.y < cut {
                    lo += p * v;
                    nl += v;
                } else {
                    hi += p * v;
                    nh += v;
                }
            }
            let lo = if nl > 0.0 {
                lo / nl
            } else {
                b.root + Vec3::Y * 0.3
            };
            let hi = if nh > 0.0 { hi / nh } else { lo };
            wet.push((lo, hi, y));
            let s = self
                .slosh
                .get(i)
                .filter(|_| self.show.is_some())
                .map_or([0.0, 0.006], |s| {
                    let k = ((f.t * 120.0) as usize).min(s.now.len().saturating_sub(1));
                    s.now.get(k).copied().unwrap_or([0.0; 2])
                });
            let mid = if x1 > x0 { (x0 + x1) * 0.5 } else { b.root.x };
            let over = ((b.fill - 1.0) / 0.3).clamp(0.0, 1.0);
            let mut damage = 0.30f32;
            let (mut wp, mut wn) = (vec![Vector4::ZERO; 4], vec![Vector3::ZERO; 4]);
            if self.show.is_some() {
                damage = 0.12;
                for (k, (t, p, n, r)) in self.webs[i]
                    .iter()
                    .filter(|q| q.0 <= f.action_t)
                    .enumerate()
                {
                    damage += 0.05;
                    let grow = 1.0 - (-(f.action_t - t + 0.01) * 40.0).exp();
                    wp[k % 4] = v4(*p, r * (0.45 + 0.55 * grow));
                    wn[k % 4] = v3(*n);
                }
            }
            damage += 0.45 * over + 0.12 * b.hurt + 0.12 * smooth(0.8, 1.0, b.fill);
            let lifted = 0.40 * smooth(0.18, 1.0, over);
            let mut m = w.figures[i].material.clone();
            for (k, v) in [
                ("fill", b.fill),
                ("gulp", b.gulp),
                (
                    "hurt",
                    if self.reduced_flash {
                        b.hurt * 0.3
                    } else {
                        b.hurt
                    },
                ),
                ("charge", b.charge),
                ("eye", b.pose.eye),
                ("over", over),
                ("damage", damage.min(0.74)),
                ("lifted", lifted),
            ] {
                m.set_shader_parameter(k, &v.to_variant());
            }
            m.set_shader_parameter(
                "surface",
                &Vector4::new(y, s[0], mid, 0.007 + s[1] + 0.008 * b.gulp).to_variant(),
            );
            m.set_shader_parameter("root", &v3(b.root).to_variant());
            m.set_shader_parameter("web", &PackedVector4Array::from(&wp[..]).to_variant());
            m.set_shader_parameter("webn", &PackedVector3Array::from(&wn[..]).to_variant());

            if let Some(l) = &mut self.glass
                && lifted > 0.0
            {
                let g = &w.figures[i];
                let p: Vec<Vec3> = g.pos.iter().map(|p| b.world.transform_point3(*p)).collect();
                let n: Vec<Vec3> = g
                    .nrm
                    .iter()
                    .map(|p| b.world.transform_vector3(*p))
                    .collect();
                shards::lift(
                    &mut l.tris,
                    &self.plates[who],
                    &p,
                    &n,
                    lifted,
                    over,
                    f.t,
                    w.cast.models[who].color,
                );
            }
        }

        // ---- lights for all
        let (mut lp, mut lc) = self.lights(w, f, &wet);
        let n = lp.len() as i32;
        lp.resize(10, Vector4::ZERO);
        lc.resize(10, Vector3::ZERO);
        let (lp, lc) = (
            PackedVector4Array::from(&lp[..]),
            PackedVector3Array::from(&lc[..]),
        );
        for m in &mut self.mats {
            m.set_shader_parameter("lp", &lp.to_variant());
            m.set_shader_parameter("lc", &lc.to_variant());
            m.set_shader_parameter("ln", &n.to_variant());
            m.set_shader_parameter("now", &f.action_t.to_variant());
        }

        // ---- cameras of the mirror and of the liquid
        let e = &f.eye;
        let (right, up) = e.axes();
        let back = (e.pos - e.at).normalize();
        let flip = |v: Vec3| Vector3::new(v.x, -v.y, v.z);
        if let Some((_, c)) = &mut self.mirror {
            c.set_fov(e.fov);
            c.set_transform(Transform3D::new(
                Basis::from_cols(flip(right), -flip(up), flip(back)),
                flip(e.pos),
            ));
        }
        if let Some((_, c)) = &mut self.below {
            c.set_fov(e.fov);
            c.set_transform(w.camera.get_transform());
        }

        // ---- deck
        let hue = |i: usize, k: usize| {
            let m = &w.cast.models[i];
            col(if k == 0 { m.color } else { second(m) })
        };
        let hues = PackedVector3Array::from(&[hue(0, 0), hue(0, 1), hue(1, 0), hue(1, 1)][..]);
        if let Some(m) = &mut self.deck {
            m.set_shader_parameter("hue", &hues.to_variant());
            let mut b = [Vector4::ZERO; 4];
            for (i, q) in f.fighters.iter().enumerate().take(4) {
                let k = 0.75 * (1.0 - smooth(0.0, 2.2, q.root.y)) * if q.gone { 0.0 } else { 1.0 };
                let r = if q.who == 1 { 0.95 } else { 0.55 };
                b[i] = Vector4::new(q.root.x, q.root.z, r, k);
            }
            m.set_shader_parameter("body", &PackedVector4Array::from(&b[..]).to_variant());
        }
        if let (Some(fl), Some(t)) = (&mut self.fluid, &mut self.spilt) {
            let b: Vec<u8> = fl
                .floor(f.action_t)
                .iter()
                .flat_map(|p| p.map(|x| (x.min(1.6) / 1.6 * 255.0) as u8))
                .collect();
            if let Some(i) = Image::create_from_data(
                MAP.0 as i32,
                MAP.1 as i32,
                false,
                Format::RGB8,
                &PackedByteArray::from(&b[..]),
            ) {
                t.update(&i);
            }
        }

        // ---- rain, and the push of the great blow
        let big = f
            .hits
            .iter()
            .filter(|h| h.hit.power > 0.65)
            .min_by(|a, b| a.age.total_cmp(&b.age));
        if let Some(m) = &mut self.rain {
            m.set_shader_parameter("mid", &v3(vec3(e.at.x, e.at.y, 0.0)).to_variant());
            m.set_shader_parameter("speed", &f.speed.to_variant());
            let g = big.map_or(Vector4::ZERO, |h| {
                v4(
                    h.hit.pos,
                    2.4 * h.hit.power * smooth(0.0, 0.12, h.age) * (-h.age * 3.0).exp(),
                )
            });
            m.set_shader_parameter("gust", &g.to_variant());
        }
        if let Some(m) = &mut self.skin {
            m.set_shader_parameter("hue", &hues.to_variant());
            let from = f
                .blast
                .map(|(p, a)| (p, a, 1.6))
                .or(big.map(|h| (h.hit.pos, h.age, h.hit.power)));
            let s = from
                .filter(|q| q.1 < 0.6)
                .map_or(Vector4::ZERO, |(p, a, k)| {
                    let d = p - e.pos;
                    let z = -d.dot(back);
                    let q = e.scale() / z * 0.5;
                    let asp = w.size.0 / w.size.1;
                    Vector4::new(
                        0.5 + d.dot(right) * q / asp,
                        0.5 - d.dot(up) * q,
                        0.03 + 0.62 * (1.0 - (-a * 6.5).exp()),
                        k * (1.0 - a / 0.6),
                    )
                });
            m.set_shader_parameter("shock", &s.to_variant());
        }

        // ---- loose things
        if let (Some(l), Some(fl)) = (&mut self.field, &self.fluid) {
            let vent = f
                .fighters
                .iter()
                .zip(w.figures.iter())
                .find(|(b, _)| b.who == 1)
                .and_then(|(b, g)| {
                    let k = (smooth(0.0, 0.08, b.change) * (1.0 - smooth(0.80, 1.0, b.change)))
                        .max(0.6 * b.charge);
                    let m = &w.cast.models[1];
                    let i = (0..m.pos.len())
                        .filter(|i| m.a0[*i][0] > 7.5)
                        .max_by(|i, j| m.pos[*i][1].total_cmp(&m.pos[*j][1]))?;
                    (k > 0.02).then(|| (b.world.transform_point3(g.pos[i]), k))
                });
            fl.air(f, vent, &mut l.tris);
            l.flush();
        }
        if let Some(mut l) = self.spray.take() {
            self.water(w, f, &mut l.tris);
            l.flush();
            self.spray = Some(l);
        }
        if let Some(l) = &mut self.glass {
            if let Some(show) = &self.show {
                let end = f.t - show.fight.clock.real(show.fight.ko.0);
                let c = [w.cast.models[0].color, w.cast.models[1].color];
                shards::splinters(&mut l.tris, f, c, Some(end), f.fighters[1].root.x);
                if let Some((p, a)) = f.blast {
                    shards::shatter(
                        &mut l.tris,
                        &self.plates[0],
                        &self.broken.0,
                        &self.broken.1,
                        p,
                        a,
                        c[0],
                    );
                }
            }
            l.flush();
        }
    }
}
