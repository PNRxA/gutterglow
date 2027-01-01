//! The fighters: ink skin with veins, the skeleton in it, and how far gone somebody is.
use godot::builtin::{Basis, Color, Transform3D, VarArray, Variant, Vector2, Vector3};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Material, MeshInstance3D, Node3D, ShaderMaterial};
use godot::meta::ToGodot;
use godot::obj::{EngineEnum, Gd, NewAlloc, NewGd};
use godot::prelude::{
    PackedFloat32Array, PackedInt32Array, PackedVector2Array, PackedVector3Array,
};
use gutterglow_stage::ease::{hash, smooth};
use gutterglow_stage::fight::Kind;
use gutterglow_stage::mesh::Model;
use gutterglow_stage::show::{Body, Cast, Frame};
use gutterglow_stage::{Affine3A, Vec3, Vec3A};

use super::data::Extra;
use super::forms::{State, of};
use crate::kit::{custom_format, shader, v3};

pub type Rgb = [f32; 3];

/// First colour, second colour, and the one that is left when he is a wight; linear.
pub const LIGHT: [[Rgb; 3]; 4] = [
    [[0.02, 0.80, 1.0], [0.40, 0.05, 1.0], [0.10, 0.95, 0.90]],
    [[1.0, 0.43, 0.02], [1.0, 0.05, 0.012], [1.0, 0.30, 0.015]],
    [[1.0, 0.06, 0.50], [0.75, 0.004, 0.04], [1.0, 0.03, 0.20]],
    [[0.62, 1.0, 0.03], [0.0, 0.62, 0.42], [0.50, 1.0, 0.06]],
];

/// A number that jumps to a new value `fps` times a second, -1..1.
pub fn jerk(t: f32, fps: f32, seed: u32) -> f32 {
    hash((t * fps) as u32 * 7919 + seed * 131) * 2.0 - 1.0
}

/// Overdraft and wight, each 0..1.
pub fn gone(f: &Frame, b: &Body) -> (f32, f32) {
    let mut over = smooth(1.0, 1.22, b.fill);
    if let Some(w) = b.wight {
        return (over, w);
    }
    if f.t == 0.0 && f.hits.is_empty() {
        // a line-up: --fill=1.3 is overdraft, 1.6 the wight
        return (over, smooth(1.35, 1.6, b.fill));
    }
    let mut wight = 0.0;
    if b.change > 0.0 {
        // it comes in three jerks, eases a little when he crouches, is whole again for the blow
        let c = b.change;
        let up = 0.45 * smooth(0.02, 0.10, c)
            + 0.2 * smooth(0.16, 0.22, c)
            + 0.35 * smooth(0.30, 0.38, c);
        let spent = f
            .hits
            .iter()
            .filter(|h| h.hit.kind == Kind::Smash)
            .map(|h| h.age)
            .fold(None, |_, a| Some(a));
        let holds = match spent {
            Some(a) => 1.0 - smooth(0.62, 1.25, a),
            None => smooth(1.0, 1.02, b.fill).max(if c < 1.0 { 1.0 } else { 0.0 }),
        };
        wight =
            up * holds * (1.0 - 0.35 * smooth(0.96, 1.0, c) * (1.0 - smooth(0.25, 0.8, b.charge)));
        if spent.is_some() {
            wight = wight.max(holds);
        }
        over = over.max(0.42 * smooth(0.0, 0.1, c));
    }
    (over, wight)
}

/// One drawn fighter.
pub struct Skin {
    pub node: Gd<MeshInstance3D>,
    mesh: Gd<ArrayMesh>,
    pub mat: Gd<ShaderMaterial>,
    bone_node: Gd<MeshInstance3D>,
    bone_mesh: Gd<ArrayMesh>,
    pub bone_mat: Gd<ShaderMaterial>,
    uv: PackedVector2Array,
    c0: PackedFloat32Array,
    c1: PackedFloat32Array,
    c2: PackedFloat32Array,
    index: PackedInt32Array,
    bkind: PackedVector2Array,
    bindex: PackedInt32Array,
    pub pos: Vec<Vec3>,
    pub nrm: Vec<Vec3>,
    pub body: Option<Body>,
    pub over: f32,
    pub wight: f32,
    pub state: Option<State>,
}

fn node(root: &mut Gd<Node3D>, mat: &Gd<ShaderMaterial>) -> (Gd<MeshInstance3D>, Gd<ArrayMesh>) {
    let mesh = ArrayMesh::new_gd();
    let mut n = MeshInstance3D::new_alloc();
    n.set_mesh(&mesh);
    n.set_material_override(&mat.clone().upcast::<Material>());
    n.set_extra_cull_margin(4.0);
    root.add_child(&n);
    (n, mesh)
}

impl Skin {
    pub fn new(root: &mut Gd<Node3D>, m: &Model, x: &Extra, who: usize) -> Self {
        let [a, b, c] = LIGHT[who];
        let v = |c: Rgb| Vector3::new(c[0], c[1], c[2]).to_variant();
        let mat = shader(
            "wight/figure",
            &[
                ("tex_a", x.a.to_variant()),
                ("tex_b", x.b.to_variant()),
                ("tint", v(a)),
                ("tint2", v(b)),
                ("tint3", v(c)),
                ("size", (m.height / 2.0).to_variant()),
            ],
        );
        let bone_mat = shader(
            "wight/bones",
            &[
                ("tint", v(a)),
                ("tint3", v(c)),
                ("size", (m.height / 2.0).to_variant()),
                (
                    "broad",
                    (if who == 1 { 0.42f32 } else { 0.18 }).to_variant(),
                ),
            ],
        );
        bone_mat.clone().set_render_priority(2);
        let (node_, mesh) = node(root, &mat);
        let (bone_node, bone_mesh) = node(root, &bone_mat);
        let pick = |a: &[[f32; 4]]| -> PackedFloat32Array {
            x.map.iter().flat_map(|i| a[*i as usize]).collect()
        };
        Self {
            node: node_,
            mesh,
            mat,
            bone_node,
            bone_mesh,
            bone_mat,
            uv: x
                .uv
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| Vector2::new(c[0], c[1]))
                .collect(),
            c0: pick(&m.a0),
            c1: pick(&m.a1),
            c2: x
                .map
                .iter()
                .flat_map(|i| {
                    let p = m.pos[*i as usize];
                    [p[0], p[1], p[2], 0.0]
                })
                .collect(),
            index: x.tris.iter().copied().collect(),
            bkind: x.bkind.iter().map(|k| Vector2::new(k[0], k[1])).collect(),
            bindex: x.btris.iter().copied().collect(),
            pos: vec![],
            nrm: vec![],
            body: None,
            over: 0.0,
            wight: 0.0,
            state: None,
        }
    }

    /// Poses skin and skeleton for this moment.
    pub fn draw(&mut self, cast: &Cast, x: &Extra, f: &Frame, i: usize) {
        let b = &f.fighters[i];
        self.put(cast, x, f, b.clone(), State::new(f, b, i));
    }
    /// An empty shape left behind `age` seconds ago, already given its build.
    pub fn leave(&mut self, cast: &Cast, x: &Extra, f: &Frame, b: &Body, age: f32) {
        let mut s = State::new(f, b, usize::MAX);
        s.t -= age;
        s.held -= age.min(s.held);
        s.ghost = (age / 1.6).clamp(0.01, 1.0);
        self.put(cast, x, f, b.clone(), s);
    }
    pub fn hide(&mut self) {
        self.node.set_visible(false);
        self.bone_node.set_visible(false);
        self.body = None;
        self.state = None;
    }
    fn put(&mut self, cast: &Cast, x: &Extra, f: &Frame, mut body: Body, s: State) {
        let b = &body.clone();
        if body.gone && f.blast.is_none() {
            self.hide();
            return;
        }
        let m = &cast.models[body.who];
        (self.over, self.wight) = (s.over, s.wight);
        self.state = Some(s);
        of(body.who).bones(m, &mut body.bones, &s);
        cast.skin(&body, &mut self.pos, &mut self.nrm);
        let t = Transform3D::new(Basis::from_diagonal(body.facing, 1.0, 1.0), v3(body.root));
        // for a moment at the border only the bones are left
        let last = f.blast.filter(|b| body.gone && b.1 < 0.15);
        let t = last.map_or(t, |(p, _)| {
            Transform3D::new(
                Basis::from_diagonal(body.facing * 1.5, 1.5, 1.5),
                v3(p - Vec3::Y * 1.6),
            )
        });
        self.node.set_visible(!body.gone);
        self.node.set_transform(t);
        let zero = vec![0.0f32; x.map.len() * 4];
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        let v: PackedVector3Array = x.map.iter().map(|k| v3(self.pos[*k as usize])).collect();
        let n: PackedVector3Array = x.map.iter().map(|k| v3(self.nrm[*k as usize])).collect();
        a.set(ArrayType::VERTEX.ord() as usize, &v.to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &n.to_variant());
        a.set(ArrayType::TEX_UV.ord() as usize, &self.uv.to_variant());
        a.set(ArrayType::CUSTOM0.ord() as usize, &self.c0.to_variant());
        a.set(ArrayType::CUSTOM1.ord() as usize, &self.c1.to_variant());
        a.set(ArrayType::CUSTOM2.ord() as usize, &self.c2.to_variant());
        a.set(
            ArrayType::CUSTOM3.ord() as usize,
            &PackedFloat32Array::from(&zero[..]).to_variant(),
        );
        a.set(ArrayType::INDEX.ord() as usize, &self.index.to_variant());
        self.mesh.clear_surfaces();
        self.mesh
            .add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a)
            .flags(custom_format())
            .done();

        let shown = (b.hurt * 1.15 - 0.12)
            .clamp(0.0, 1.0)
            .max(self.wight)
            .max(last.map_or(0.0, |b| 1.0 - b.1 / 0.15))
            * if s.ghost > 0.0 { 0.0 } else { 1.0 };
        self.bone_node
            .set_visible((!body.gone || last.is_some()) && shown > 0.01);
        self.bone_node.set_transform(t);
        if shown > 0.01 {
            let (mut p, mut n) = (vec![], vec![]);
            x.bones(&cast.rigs[body.who].skin(&body.bones), &mut p, &mut n);
            let mut a = VarArray::new();
            a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
            let v: PackedVector3Array = p.iter().map(|p| v3(*p)).collect();
            let n: PackedVector3Array = n.iter().map(|p| v3(*p)).collect();
            a.set(ArrayType::VERTEX.ord() as usize, &v.to_variant());
            a.set(ArrayType::NORMAL.ord() as usize, &n.to_variant());
            a.set(ArrayType::TEX_UV.ord() as usize, &self.bkind.to_variant());
            a.set(ArrayType::INDEX.ord() as usize, &self.bindex.to_variant());
            self.bone_mesh.clear_surfaces();
            self.bone_mesh
                .add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
        }
        for (k, v) in [
            ("fill", if s.ghost > 0.0 { 0.0 } else { b.fill }),
            ("gulp", b.gulp),
            ("hurt", b.hurt),
            ("charge", b.charge),
            ("over", self.over),
            ("wight", self.wight),
            ("time", f.t),
            ("shown", shown),
            ("facing", b.facing),
            ("ghost", s.ghost),
            ("sign", 1.0 - s.wight * (1.0 - of(body.who).sign())),
        ] {
            self.mat.set_shader_parameter(k, &v.to_variant());
            self.bone_mat.set_shader_parameter(k, &v.to_variant());
        }
        self.body = Some(body);
    }

    pub fn world(&self) -> Affine3A {
        self.body.as_ref().map_or(Affine3A::IDENTITY, |b| b.world)
    }
    /// A bone's place in the world.
    pub fn at(&self, i: usize) -> Vec3 {
        self.body.as_ref().map_or(Vec3::ZERO, |b| {
            b.world.transform_point3a(b.bones[i].translation).into()
        })
    }
    /// A point of the rest pose, stuck to a bone.
    pub fn on(&self, m: &Model, bone: usize, rest: Vec3A) -> Vec3 {
        self.body.as_ref().map_or(Vec3::ZERO, |b| {
            b.world
                .transform_point3a(b.bones[bone].transform_point3a(rest - m.rest(bone)))
                .into()
        })
    }
    pub fn vertex(&self, i: u32) -> Vec3 {
        self.world().transform_point3(self.pos[i as usize])
    }
    pub fn heart(&self, m: &Model) -> Vec3 {
        self.on(m, m.bone("chest"), Vec3A::from_array(m.heart))
    }
}

pub fn rgb(c: Rgb, a: f32) -> Color {
    Color::from_rgba(c[0], c[1], c[2], a)
}
/// Towards the single colour of the wight.
pub fn hue(who: usize, second: f32, wight: f32) -> Rgb {
    let [a, b, c] = LIGHT[who];
    std::array::from_fn(|i| (a[i] + (b[i] - a[i]) * second) * (1.0 - wight) + c[i] * wight)
}
