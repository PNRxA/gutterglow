//! A drawn film: `gutterglow-drawn` makes every sheet with a brush; here they are hung in front of the painted plates,
//! and the camera adds a little glow. 24 pictures a second, whatever the screen does.
use super::{Scene, Style, World};
use crate::kit::{Layer, shader, v3};
use godot::builtin::Basis;
use godot::builtin::{Color, PackedByteArray, Transform3D, Vector2, Vector3, Vector4};
use godot::classes::control::LayoutPreset;
use godot::classes::environment::{BgMode, GlowBlendMode, ToneMapper};
use godot::classes::image::Format;
use godot::classes::{
    CanvasLayer, ColorRect, Environment, FileAccess, Image, ImageTexture, ShaderMaterial,
    WorldEnvironment,
};
use godot::meta::ToGodot;
use godot::obj::{Gd, NewAlloc, NewGd};
use gutterglow_drawn::brush::{Canvas, Rgb};
use gutterglow_drawn::figure::{HAZE, POTS};
use gutterglow_drawn::film::{FPS, Film, Shot};
use gutterglow_drawn::plates::{PLATES, paper};
use gutterglow_stage::fight::PLATFORMS;
use gutterglow_stage::show::{Cast, Frame};
use gutterglow_stage::{Vec3, vec2, vec3};

struct Hung {
    layer: Layer,
    material: Gd<ShaderMaterial>,
    /// the drawing that is on it
    id: Option<u32>,
}

#[derive(Default)]
pub struct Drawn {
    calm: bool,
    film: Option<Film>,
    plates: Vec<Gd<ShaderMaterial>>,
    cels: Vec<Hung>,
    back: Option<Hung>,
    front: Option<Hung>,
    paper: Option<Gd<ShaderMaterial>>,
    tick: Option<u32>,
}

fn picture(c: &Canvas) -> Gd<ImageTexture> {
    let b = PackedByteArray::from(c.bytes());
    match Image::create_from_data(c.w as i32, c.h as i32, false, Format::RGBA8, &b)
        .and_then(|i| ImageTexture::create_from_image(&i))
    {
        Some(t) => t,
        None => panic!("no texture of {} x {}", c.w, c.h),
    }
}

fn painted(name: &str) -> Gd<ImageTexture> {
    let mut i = Image::new_gd();
    let b = FileAccess::get_file_as_bytes(&format!("res://assets/drawn/{name}.webp"));
    if i.load_webp_from_buffer(&b) != godot::global::Error::OK {
        panic!("no plate {name}; tools/plates.sh paints it");
    }
    i.generate_mipmaps();
    match ImageTexture::create_from_image(&i) {
        Some(t) => t,
        None => panic!("no texture for {name}"),
    }
}

fn linear(c: Rgb) -> Vector3 {
    let l = Color::from_rgb(c[0], c[1], c[2]).srgb_to_linear();
    Vector3::new(l.r, l.g, l.b)
}

impl Drawn {
    /// For people who do not bear flashes.
    pub fn calm() -> Self {
        Self {
            calm: true,
            ..Self::default()
        }
    }

    fn hang(w: &mut World, order: i32, screen: bool) -> Hung {
        let mut material = shader("drawn/cel", &[("screen", screen.to_variant())]);
        material.set_render_priority(order);
        let mut layer = Layer::new(w.root, &material);
        if screen {
            let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
            layer
                .tris
                .quad(q.map(|p| vec3(p.0, p.1, 0.0)), Color::WHITE);
            layer.flush();
            layer.node.set_extra_cull_margin(16000.0);
        }
        Hung {
            layer,
            material,
            id: None,
        }
    }

    fn show(&mut self, w: &mut World, s: &Shot, tick: u32) {
        let e = &s.view.eye;
        let (right, up) = e.axes();
        w.camera.set_fov(e.fov);
        w.camera.set_transform(Transform3D::new(
            Basis::from_cols(v3(right), v3(up), v3((e.pos - e.at).normalize())),
            v3(e.pos),
        ));
        for (h, c) in [(&mut self.back, &s.back), (&mut self.front, &s.front)] {
            if let Some(h) = h {
                h.material
                    .set_shader_parameter("tex", &picture(c).to_variant());
            }
        }
        for (i, h) in self.cels.iter_mut().enumerate() {
            let c = s.cards.get(i);
            h.layer.node.set_visible(c.is_some());
            let Some(c) = c else { continue };
            let id = c.id * 4 + c.who as u32;
            if h.id != Some(id) || w.scene != Scene::Fight {
                h.material
                    .set_shader_parameter("tex", &picture(&c.cel.sheet).to_variant());
                h.id = Some(id);
            }
            h.layer.tris.quad(c.corner, Color::WHITE);
            h.layer.flush();
        }
        // light of the paint on the set
        let mut lamps = [(Vector4::ZERO, Vector3::ZERO); 2];
        for (l, c) in lamps.iter_mut().zip(&s.cards) {
            let mid = c.corner.iter().sum::<Vec3>() / 4.0;
            let p = s.view.px(mid) / s.view.size;
            let k = 0.75 * self.film.as_ref().map_or(0.0, |f| f.light(c.who));
            *l = (
                Vector4::new(
                    p.x,
                    p.y,
                    s.view.size.x / s.view.size.y,
                    k + 1.6 * s.mood.light,
                ),
                linear(if s.mood.light > 0.15 {
                    s.mood.tint
                } else {
                    POTS[c.who].base
                }),
            );
        }
        for (i, m) in self.plates.iter_mut().enumerate() {
            m.set_shader_parameter("dark", &(s.mood.dark * 0.92).to_variant());
            for (k, l) in lamps.iter().enumerate() {
                m.set_shader_parameter(&format!("lamp{k}"), &l.0.to_variant());
                m.set_shader_parameter(&format!("paint{k}"), &l.1.to_variant());
            }
            if i == 0 {
                // the clouds move on, one step in six pictures
                let d = (tick / 6) as f32 * 0.00012;
                m.set_shader_parameter("drift", &Vector2::new(d, 0.0).to_variant());
            }
        }
        if let Some(m) = self.plates.last_mut() {
            // nothing stands in front of an impact picture
            m.set_shader_parameter("takes", &0.0f32.to_variant());
            let shown = if s.mood.impact { 0.0f32 } else { 1.0 };
            m.set_shader_parameter("shown", &shown.to_variant());
        }
        if let Some(m) = &mut self.paper {
            let n = tick / 3 % 3;
            m.set_shader_parameter(
                "place",
                &Vector2::new(0.37 * n as f32, 0.21 * n as f32).to_variant(),
            );
        }
    }
}

impl Style for Drawn {
    fn material(&mut self, _who: usize, _cast: &Cast) -> Gd<ShaderMaterial> {
        // the figures of the base only sit for the drawing and are never seen
        shader("drawn/cel", &[])
    }

    fn setup(&mut self, w: &mut World) {
        let mut e = Environment::new_gd();
        e.set_background(BgMode::COLOR);
        e.set_bg_color(Color::from_rgb(HAZE[0], HAZE[1], HAZE[2]));
        e.set_tonemapper(ToneMapper::LINEAR);
        e.set_glow_enabled(true);
        e.set_glow_blend_mode(GlowBlendMode::SCREEN);
        e.set_glow_intensity(0.55);
        e.set_glow_strength(1.0);
        e.set_glow_bloom(0.0);
        e.set_glow_hdr_bleed_threshold(0.98);
        e.set_glow_hdr_bleed_scale(1.6);
        for (i, k) in [0.0, 0.5, 0.8, 0.8, 0.5, 0.2, 0.0].into_iter().enumerate() {
            e.set_glow_level(i as i32, k);
        }
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&e);
        w.root.add_child(&we);

        let cast = Cast::load(|n| {
            FileAccess::get_file_as_bytes(&format!("res://assets/fighters/{n}.ggf")).to_vec()
        });
        let cast = match cast {
            Ok(c) => c,
            Err(e) => panic!("{e}"),
        };
        let size = vec2(w.size.0, w.size.1);
        self.film = Some(Film::new(cast, w.scene == Scene::Fight, size, self.calm));

        if w.scene != Scene::Sheet {
            for (i, p) in PLATES.iter().enumerate() {
                let mut m = shader("drawn/plate", &[("tex", painted(p.name).to_variant())]);
                m.set_render_priority(if p.name == "front" { 40 } else { i as i32 - 60 });
                let mut l = Layer::new(w.root, &m);
                let at: &[(f32, f32)] = match p.name {
                    "cabin" if w.scene == Scene::Fight => &[
                        (PLATFORMS[0].0, PLATFORMS[0].1),
                        (PLATFORMS[1].0, PLATFORMS[1].1),
                    ],
                    "cabin" => &[],
                    _ => &[(0.0, 0.0)],
                };
                for (x, y) in at {
                    let c = p.mid + vec2(*x, *y);
                    let h = p.size * 0.5;
                    let q = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|k| {
                        if p.flat {
                            vec3(c.x + h.x * k.0, 0.0, p.z - h.y * k.1)
                        } else {
                            vec3(c.x + h.x * k.0, c.y + h.y * k.1, p.z)
                        }
                    });
                    l.tris.quad(q, Color::WHITE);
                }
                l.flush();
                self.plates.push(m);
            }
        }
        self.back = Some(Self::hang(w, 0, true));
        for i in 0..w.figures.len() {
            self.cels.push(Self::hang(w, 1 + i as i32, false));
        }
        self.front = Some(Self::hang(w, 30, true));

        let n = 512;
        let tile: Vec<u8> = paper(n).into_iter().map(|v| (v * 255.0) as u8).collect();
        let tile = Image::create_from_data(
            n as i32,
            n as i32,
            false,
            Format::L8,
            &PackedByteArray::from(tile),
        )
        .and_then(|i| ImageTexture::create_from_image(&i));
        let m = shader(
            "drawn/paper",
            &[
                ("grain", tile.to_variant()),
                ("scale", (size.y / 1080.0).to_variant()),
            ],
        );
        let mut top = CanvasLayer::new_alloc();
        let mut r = ColorRect::new_alloc();
        r.set_anchors_preset(LayoutPreset::FULL_RECT);
        r.set_material(&m);
        top.add_child(&r);
        w.root.add_child(&top);
        self.paper = Some(m);
    }

    fn frame(&mut self, w: &mut World, f: &Frame) {
        for g in w.figures.iter_mut() {
            g.node.set_visible(false);
        }
        let tick = (f.t * FPS + 0.01).floor() as u32;
        if self.tick == Some(tick) {
            // the same picture; the base has moved the camera already
            if let Some(s) = self.film.as_ref().filter(|_| w.scene == Scene::Fight) {
                let e = s.eye(f.t);
                let (right, up) = e.axes();
                w.camera.set_transform(Transform3D::new(
                    Basis::from_cols(v3(right), v3(up), v3((e.pos - e.at).normalize())),
                    v3(e.pos),
                ));
            }
            return;
        }
        self.tick = Some(tick);
        let Some(film) = &mut self.film else { return };
        let s = if w.scene == Scene::Fight {
            film.shot(f.t)
        } else {
            film.still(f, 1)
        };
        self.show(w, &s, tick);
    }
}
