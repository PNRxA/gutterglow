//! `wight`: ink-black engraved figures; light grows through them in veins, and too much of it makes something else of them.
mod data;
mod figure;
mod forms;
mod fx;
mod stage;

use super::{Scene, Shape, Style, World};
use crate::kit::{Layer, Tris, col, shader};
use data::Extra;
use figure::{Skin, hue};
use fx::{Fx, View};
use godot::builtin::{Color, Vector4};
use godot::classes::environment::{BgMode, GlowBlendMode, ToneMapper};
use godot::classes::{Environment, ShaderMaterial, WorldEnvironment};
use godot::meta::ToGodot;
use godot::obj::{Gd, NewAlloc, NewGd};
use gutterglow_stage::ease::smooth;
use gutterglow_stage::show::{Cast, Frame};
use gutterglow_stage::vec3;

#[derive(Default)]
pub struct Wight {
    /// softer bursts, for those who cannot take flashes
    reduced_flash: bool,
    /// black shapes on a pale ground, nothing else: for judging silhouettes
    shapes: bool,
    extra: Vec<Extra>,
    skins: Vec<Skin>,
    /// empty shapes that somebody has left behind: whose, and its skin
    husks: Vec<(usize, Skin)>,
    fx: Option<Fx>,
    /// everything that knows the haze and the two lights in it
    air: Vec<Gd<ShaderMaterial>>,
}

fn full(root: &mut Gd<godot::classes::Node3D>, m: &Gd<ShaderMaterial>) {
    let mut l = Layer::new(root, m);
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
}

impl Wight {
    pub fn shapes() -> Self {
        Self {
            shapes: true,
            ..Self::default()
        }
    }
    pub fn calm() -> Self {
        Self {
            reduced_flash: true,
            ..Self::default()
        }
    }
    fn solid(&mut self, w: &mut World, swing: f32, make: &dyn Fn(&mut Tris)) {
        let m = shader("wight/stage", &[("swing", swing.to_variant())]);
        let mut l = Layer::new(w.root, &m);
        make(&mut l.tris);
        l.flush();
        l.node.set_extra_cull_margin(20.0);
        self.air.push(m);
    }
}

impl Style for Wight {
    fn shape(&self, f: &Frame, i: usize) -> Shape {
        let b = &f.fighters[i];
        let s = forms::State::new(f, b, i);
        if s.over <= 0.0 && s.wight <= 0.0 {
            return Shape::default();
        }
        forms::of(b.who).shape(&s)
    }

    fn material(&mut self, _: usize, _: &Cast) -> Gd<ShaderMaterial> {
        // the base's own nodes stay hidden; `Skin` draws
        shader("wight/ink", &[])
    }

    fn setup(&mut self, w: &mut World) {
        let mut e = Environment::new_gd();
        e.set_background(BgMode::COLOR);
        e.set_bg_color(Color::from_rgb(0.05, 0.055, 0.04));
        e.set_tonemapper(ToneMapper::LINEAR);
        e.set_tonemap_exposure(1.0);
        e.set_glow_enabled(true);
        e.set_glow_blend_mode(GlowBlendMode::ADDITIVE);
        e.set_glow_hdr_bleed_threshold(0.80);
        e.set_glow_intensity(0.42);
        e.set_glow_strength(0.9);
        e.set_glow_bloom(0.0);
        for (i, k) in [0.0, 0.7, 0.8, 0.6, 0.35, 0.0, 0.0].iter().enumerate() {
            e.set_glow_level(i as i32, *k);
        }
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&e);
        w.root.add_child(&we);

        let mut sky = shader("wight/sky", &[]);
        sky.set_render_priority(-100);
        if !self.shapes {
            full(w.root, &sky);
        }
        self.air.push(sky);
        if self.shapes {
            e.set_bg_color(Color::from_rgb(0.62, 0.62, 0.58));
            e.set_glow_enabled(false);
        }
        if w.scene != Scene::Sheet && !self.shapes {
            // the wights need the room
            let alone = w.scene == Scene::Forms;
            let fight = matches!(w.scene, Scene::Fight | Scene::Forms);
            self.solid(w, 0.0, &|l| {
                stage::slab(l);
                stage::behind(l);
                if fight {
                    if !alone {
                        stage::platforms(l);
                    }
                    stage::before(l);
                }
            });
            self.solid(w, 1.0, &stage::giant);
            let mut m = shader("wight/water", &[]);
            m.set_render_priority(-50);
            let mut l = Layer::new(w.root, &m);
            let y = stage::WATER;
            l.tris.quad(
                [
                    vec3(-90.0, y, 12.0),
                    vec3(90.0, y, 12.0),
                    vec3(90.0, y, -110.0),
                    vec3(-90.0, y, -110.0),
                ],
                Color::WHITE,
            );
            l.flush();
            self.air.push(m);
        }
        self.extra = w.cast.models.iter().map(Extra::load).collect();
        for g in w.figures.iter() {
            let s = Skin::new(w.root, &w.cast.models[g.who], &self.extra[g.who], g.who);
            self.air.push(s.mat.clone());
            self.skins.push(s);
        }
        let mut ink = shader("wight/ink", &[]);
        ink.set_render_priority(4);
        let mut hot = shader("wight/hot", &[]);
        hot.set_render_priority(6);
        let grown = shader("wight/grown", &[]);
        let mut fx = Fx {
            flesh: Layer::new(w.root, &grown),
            ink: Layer::new(w.root, &ink),
            hot: Layer::new(w.root, &hot),
            calm: self.reduced_flash,
        };
        self.air.push(grown);
        for l in [&mut fx.ink, &mut fx.hot, &mut fx.flesh] {
            l.node.set_extra_cull_margin(16000.0);
        }
        self.fx = Some(fx);
        let mut lens = shader("wight/lens", &[]);
        lens.set_render_priority(100);
        if !self.shapes {
            full(w.root, &lens);
        }
        self.air.push(lens);
    }

    fn frame(&mut self, w: &mut World, f: &Frame) {
        for g in w.figures.iter_mut() {
            g.node.set_visible(false);
        }
        for (i, s) in self.skins.iter_mut().enumerate() {
            s.draw(w.cast, &self.extra[f.fighters[i].who], f, i);
        }
        let mut wake = 0.0f32;
        let mut stir = [0.0; 3];
        let mut lamps = vec![];
        // the two brightest light the place
        let bright = |s: &Skin| {
            s.body
                .as_ref()
                .map_or(0.0, |b| if b.gone { -1.0 } else { b.fill + s.wight })
        };
        let mut by: Vec<&Skin> = self.skins.iter().collect();
        if w.scene != Scene::Fight {
            by.sort_by(|a, b| bright(b).total_cmp(&bright(a)));
        }
        for s in by.into_iter().take(2) {
            let Some(b) = &s.body else { continue };
            let h = s.heart(&w.cast.models[b.who]);
            let on = if b.gone || w.scene == Scene::Lineup {
                0.0
            } else {
                (smooth(0.0, 1.0, b.fill) * 0.7 + 0.35 * s.over)
                    * if w.scene == Scene::Forms { 0.55 } else { 1.0 }
                    + if b.who == 1 { 0.9 } else { 0.25 } * s.wight
            };
            if s.wight > wake {
                wake = s.wight;
                stir = hue(b.who, 0.0, 1.0);
            }
            lamps.push((
                Vector4::new(h.x, h.y, h.z + 0.2, on),
                col(hue(b.who, 0.0, s.wight)),
            ));
        }
        for m in &mut self.air {
            for (i, (l, c)) in lamps.iter().enumerate() {
                m.set_shader_parameter(&format!("lamp{i}"), &l.to_variant());
                m.set_shader_parameter(&format!("lamp{i}_hue"), &c.to_variant());
            }
            m.set_shader_parameter("time", &f.t.to_variant());
            if self.shapes {
                m.set_shader_parameter("shape_only", &1.0f32.to_variant());
            }
            m.set_shader_parameter("stir", &wake.to_variant());
            m.set_shader_parameter("stir_hue", &col(stir).to_variant());
        }
        let (right, up) = f.eye.axes();
        let v = View {
            eye: f.eye.pos,
            right,
            up,
            px: 2.0 * (f.eye.fov.to_radians() * 0.5).tan() / w.size.1.max(1.0),
        };
        for (_, h) in &mut self.husks {
            h.hide();
        }
        let mut used = vec![];
        for (b, age) in &f.ghosts {
            let free = |k: &usize| self.husks[*k].0 == b.who && !used.contains(k);
            let k = match (0..self.husks.len()).find(free) {
                Some(k) => k,
                None => {
                    let s = Skin::new(w.root, &w.cast.models[b.who], &self.extra[b.who], b.who);
                    self.air.push(s.mat.clone());
                    self.husks.push((b.who, s));
                    self.husks.len() - 1
                }
            };
            used.push(k);
            let mut b = b.clone();
            b.gone = false;
            let st = forms::State::new(f, &b, usize::MAX);
            let shape = forms::of(b.who).shape(&st);
            w.cast.reshape(&mut b, &shape);
            self.husks[k]
                .1
                .leave(w.cast, &self.extra[b.who], f, &b, *age);
            if let Some(fx) = &mut self.fx {
                fx.grow(w.cast, &self.husks[k].1, &v);
            }
        }
        if self.shapes {
            for s in &mut self.skins {
                s.bone_mat
                    .set_shader_parameter("shape_only", &1.0f32.to_variant());
            }
            if let Some(fx) = &mut self.fx {
                fx.hot.node.set_visible(false);
                fx.ink.node.set_visible(false);
            }
        }
        if let Some(fx) = &mut self.fx {
            fx.frame(
                w.cast,
                &self.extra,
                &self.skins,
                f,
                &v,
                matches!(w.scene, Scene::Fight | Scene::Forms),
            );
        }
    }
}
