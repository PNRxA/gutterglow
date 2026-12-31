//! The animatic: black figures with a rim, flat grey, simple marks for light and blows. For judging motion only.
use super::{Scene, Shape, Style, World};
use crate::kit::{Layer, col, shader, v3};
use godot::builtin::{Color, Vector3};
use godot::classes::base_material_3d::{Flags, ShadingMode, Transparency};
use godot::classes::environment::{BgMode, ToneMapper};
use godot::classes::{Environment, ShaderMaterial, StandardMaterial3D, WorldEnvironment};
use godot::meta::ToGodot;
use godot::obj::{Gd, NewAlloc, NewGd};
use gutterglow_stage::fight::{EDGE, PLATFORMS};
use gutterglow_stage::show::{Cast, Frame};
use gutterglow_stage::vec3;

#[derive(Default)]
pub struct Plain {
    /// fill by the way from the heart instead of by height
    pub heart: bool,
    pub glow: Option<Layer>,
}

fn rgb(c: [f32; 3], a: f32) -> Color {
    Color::from_rgba(c[0], c[1], c[2], a)
}

impl Style for Plain {
    fn shape(&self, f: &Frame, i: usize) -> Shape {
        // only to show that it can be done
        let k = if self.heart {
            ((f.fighters[i].fill - 1.0) / 0.3).clamp(0.0, 1.0)
        } else {
            0.0
        };
        Shape {
            arm: [1.0, 1.35],
            fore: [1.0, 1.35],
            finger: [1.2, 3.0],
            neck: 1.5,
            strips: 1.8,
            thin: 0.85,
            claw: 1.0,
            ..Shape::default()
        }
        .part(k)
    }

    fn material(&mut self, who: usize, cast: &Cast) -> Gd<ShaderMaterial> {
        let m = &cast.models[who];
        let by_heart = if self.heart { 1.0f32 } else { 0.0 };
        shader(
            "plain/figure",
            &[
                ("tint", col(m.color).to_variant()),
                ("tint2", col(m.color2).to_variant()),
                ("by_heart", by_heart.to_variant()),
            ],
        )
    }

    fn setup(&mut self, w: &mut World) {
        let mut e = Environment::new_gd();
        e.set_background(BgMode::COLOR);
        e.set_bg_color(Color::from_rgb(0.3, 0.3, 0.3));
        e.set_tonemapper(ToneMapper::LINEAR);
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&e);
        w.root.add_child(&we);

        let mut air = shader("plain/sky", &[]);
        air.set_render_priority(-100);
        let mut sky = Layer::new(w.root, &air);
        sky.tris.quad(
            [
                vec3(-1.0, -1.0, 0.0),
                vec3(1.0, -1.0, 0.0),
                vec3(1.0, 1.0, 0.0),
                vec3(-1.0, 1.0, 0.0),
            ],
            Color::WHITE,
        );
        sky.flush();
        sky.node.set_extra_cull_margin(16000.0);

        if w.scene != Scene::Sheet {
            let mut s = Layer::new(w.root, &shader("plain/stage", &[]));
            let c = Color::from_rgb(0.115, 0.118, 0.125);
            s.tris
                .block(vec3(-EDGE, -1.1, -1.7), vec3(EDGE, 0.0, 1.7), c);
            s.tris.block(
                vec3(-EDGE + 1.6, -2.6, -1.3),
                vec3(EDGE - 1.6, -1.1, 1.3),
                c,
            );
            if w.scene == Scene::Fight {
                for (x, y, h) in PLATFORMS {
                    s.tris
                        .block(vec3(x - h, y - 0.16, -1.1), vec3(x + h, y, 1.1), c);
                }
            }
            s.flush();
        }

        let mut m = StandardMaterial3D::new_gd();
        m.set_shading_mode(ShadingMode::UNSHADED);
        m.set_transparency(Transparency::ALPHA);
        m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        m.set_cull_mode(godot::classes::base_material_3d::CullMode::DISABLED);
        self.glow = Some(Layer::new(w.root, &m));
    }

    fn frame(&mut self, w: &mut World, f: &Frame) {
        for (g, b) in w.figures.iter_mut().zip(&f.fighters) {
            for (k, v) in [
                ("fill", b.fill),
                ("gulp", b.gulp),
                ("hurt", b.hurt),
                ("charge", b.charge),
                ("eye", b.pose.eye),
            ] {
                g.material.set_shader_parameter(k, &v.to_variant());
            }
        }
        let Some(l) = &mut self.glow else { return };
        let (right, up) = f.eye.axes();
        for r in &f.ribbons {
            let c = w.cast.models[r.fighter].color;
            for q in r.points.windows(2) {
                let k = |age: f32| (1.0 - age / 0.10).max(0.0) * 0.75;
                let v = |p, a| (p, rgb(c, a));
                let (a, b) = (&q[0], &q[1]);
                let n = gutterglow_stage::Vec3::Z;
                let i: Vec<i32> = [v(a.0, 0.0), v(a.1, k(a.2)), v(b.1, k(b.2)), v(b.0, 0.0)]
                    .into_iter()
                    .map(|(p, c)| l.tris.vertex(p, n, c, (0.0, 0.0)))
                    .collect();
                l.tris.i.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
            }
        }
        // ring of n corners, so that nothing here needs a texture
        let mut ring = |p: gutterglow_stage::Vec3, r0: f32, r1: f32, c: Color| {
            for i in 0..24 {
                let d = |k: i32| {
                    let a = k as f32 / 24.0 * std::f32::consts::TAU;
                    right * a.cos() + up * a.sin()
                };
                l.tris.quad(
                    [
                        p + d(i) * r0,
                        p + d(i) * r1,
                        p + d(i + 1) * r1,
                        p + d(i + 1) * r0,
                    ],
                    c,
                );
            }
        };
        for m in &f.motes {
            ring(m.pos, 0.0, m.size, Color::from_rgb(1.0, 0.98, 0.85));
            ring(
                m.pos,
                m.size,
                m.size * 1.8,
                Color::from_rgba(1.0, 0.95, 0.7, 0.25),
            );
        }
        for h in &f.hits {
            let (p, a) = (h.hit.power, h.age);
            let at = h.hit.pos + vec3(0.0, 0.0, 0.5);
            if a < 0.09 {
                ring(at, 0.0, 0.15 + 0.6 * p * (1.0 - a / 0.12), Color::WHITE);
            }
            if a < 0.4 {
                let k = 1.0 - a / 0.4;
                let r = (0.3 + 2.6 * p) * (1.0 - k * k * k);
                ring(
                    at,
                    r,
                    r + 0.10 * k + 0.01,
                    Color::from_rgba(1.0, 1.0, 1.0, 0.7 * k),
                );
            }
        }
        if let Some((p, a)) = f.blast {
            let k = (1.0 - a / 0.7).max(0.0);
            let r = 1.0 + 7.0 * (1.0 - k * k * k);
            ring(p, 0.0, r * k, rgb(w.cast.models[0].color, 0.9 * k));
            ring(p, r, r + 0.8 * k, Color::from_rgba(1.0, 1.0, 1.0, k));
        }
        l.node
            .set_position(Vector3::ZERO + v3(gutterglow_stage::Vec3::ZERO));
        l.flush();
    }
}
