//! The fighters: ink skin with veins, the skeleton in it, and how far gone somebody is.
use godot::builtin::{Basis, Color, Transform3D, VarArray, Variant, Vector2, Vector3};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Material, MeshInstance3D, Node3D, ShaderMaterial};
use godot::meta::ToGodot;
use godot::obj::{EngineEnum, Gd, NewAlloc, NewGd};
use godot::prelude::{
    PackedFloat32Array, PackedInt32Array, PackedVector2Array, PackedVector3Array,
};
use gutterglow_stage::body::Shape;
use gutterglow_stage::ease::{hash, smooth};
use gutterglow_stage::fight::Kind;
use gutterglow_stage::mesh::Model;
use gutterglow_stage::show::{Body, Cast, Frame};
use gutterglow_stage::{Affine3A, Mat3A, Vec3, Vec3A};

use super::data::Extra;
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
pub fn gone(f: &Frame, i: usize) -> (f32, f32) {
    let b = &f.fighters[i];
    let mut over = smooth(1.0, 1.22, b.fill);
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

pub fn shape(f: &Frame, i: usize) -> Shape {
    let (over, wight) = gone(f, i);
    if over <= 0.0 && wight <= 0.0 {
        return Shape::default();
    }
    let big = f.fighters[i].who == 1;
    // the glove's fingers are as thick as arms already
    let glove = if big { 0.62 } else { 1.0 };
    let o = Shape {
        arm: [1.12; 2],
        fore: [1.18, 1.22],
        hand: [1.0, 1.12],
        finger: [1.0 + 0.9 * glove, 2.0],
        neck: 1.35,
        thin: 0.86,
        cloth: 1.15,
        strips: 1.9,
        claw: 0.95,
        ..Shape::default()
    }
    .part(over);
    let smash = f.hits.iter().any(|h| h.hit.kind == Kind::Smash);
    let w = Shape {
        arm: [1.42, 1.60],
        fore: [1.42, 1.72],
        hand: [1.0, 1.5],
        finger: [1.0 + 1.35 * glove, 2.7],
        neck: 2.6,
        head: 0.86,
        torso: if big { 1.22 } else { 1.12 },
        leg: if big { 1.30 } else { 1.12 },
        thin: if big { 0.56 } else { 0.72 },
        cloth: 1.45,
        strips: 3.0,
        reach: if smash { 0.55 } else { 1.0 },
        claw: 1.0,
    };
    let mut s = mix(&o, &w, wight);
    // limbs are pulled at from inside
    let j = |n: u32, a: f32| 1.0 + a * wight * jerk(f.t, 22.0, n) * hash((f.t * 5.0) as u32 + n);
    for k in 0..2 {
        s.arm[k] *= j(k as u32, 0.16);
        s.fore[k] *= j(3 + k as u32, 0.18);
        s.finger[k] *= j(6 + k as u32, 0.30);
    }
    s.neck *= j(9, 0.22);
    s
}
fn mix(a: &Shape, b: &Shape, t: f32) -> Shape {
    let f = |x: f32, y: f32| x + (y - x) * t;
    let g = |x: [f32; 2], y: [f32; 2]| [f(x[0], y[0]), f(x[1], y[1])];
    Shape {
        arm: g(a.arm, b.arm),
        fore: g(a.fore, b.fore),
        hand: g(a.hand, b.hand),
        finger: g(a.finger, b.finger),
        neck: f(a.neck, b.neck),
        head: f(a.head, b.head),
        torso: f(a.torso, b.torso),
        leg: f(a.leg, b.leg),
        thin: f(a.thin, b.thin),
        cloth: f(a.cloth, b.cloth),
        strips: f(a.strips, b.strips),
        reach: f(a.reach, b.reach),
        claw: f(a.claw, b.claw),
    }
}

/// Turns bone `i` and all that hangs on it.
fn turn(m: &Model, b: &mut [Affine3A], i: usize, about: Vec3A, r: Mat3A) {
    let mut on = vec![false; b.len()];
    on[i] = true;
    for k in 0..b.len() {
        let p = m.bones[k].parent;
        if p >= 0 && on[p as usize] {
            on[k] = true;
        }
        if on[k] {
            b[k] = Affine3A {
                matrix3: r * b[k].matrix3,
                translation: about + r * (b[k].translation - about),
            };
        }
    }
}
fn axis(a: Vec3A, d: f32) -> Mat3A {
    Mat3A::from_axis_angle(a.normalize_or(Vec3A::Y).into(), d.to_radians())
}

/// Joints that no longer mind which way they are made to bend.
pub fn wrong(m: &Model, body: &mut Body, wight: f32, t: f32, aim: bool) {
    if wight <= 0.01 {
        return;
    }
    let bone = |n: &str| m.bone(n);
    let b = &mut body.bones;
    let j = |n: u32| jerk(t, 20.0, n) * hash((t * 6.0) as u32 * 3 + n);
    // now and then something in him pulls the whole trunk over
    let sp = bone("spine");
    let at = b[sp].translation;
    let fit = smooth(0.35, 0.6, hash((t * 7.0) as u32 * 5 + 2)) * jerk(t, 7.0, 95).signum();
    // not while the fist has to be where the blow lands
    let fit = if aim { fit * 0.15 } else { fit };
    let r = axis(Vec3A::Z, wight * (19.0 * fit + 3.0 * j(96)))
        * axis(Vec3A::Y, wight * (24.0 * fit + 6.0 * j(97)));
    turn(m, b, sp, at, r);
    for (s, g, flip) in [("r", 1.0, 0.35), ("l", -1.0, 0.95)] {
        let (up, fo, ha) = (
            bone(&format!("{s}uparm")),
            bone(&format!("{s}fore")),
            bone(&format!("{s}hand")),
        );
        // elbows ride up over the line from shoulder to hand
        let (sh, wr) = (b[up].translation, b[ha].translation);
        let line = wr - sh;
        let el = b[fo].translation - sh;
        let off = el - line * (el.dot(line) / line.length_squared().max(1e-4));
        // the way that brings the elbow up
        let want = (Vec3A::Y + Vec3A::Z * 0.3 * g).normalize();
        let l = line.normalize_or(Vec3A::X);
        let want = (want - l * want.dot(l)).normalize_or(Vec3A::Y);
        let have = off.normalize_or(-Vec3A::Y);
        let a = have.cross(want).dot(l).atan2(have.dot(want)).to_degrees();
        let a = a * flip * wight + 24.0 * wight * j(20 + up as u32);
        let r = axis(l, a);
        turn(m, b, up, sh, r);
        let back = axis(l, -a * 0.8);
        turn(m, b, ha, wr, back);
        turn(
            m,
            b,
            ha,
            wr,
            axis(Vec3A::Z, 36.0 * wight * j(40 + ha as u32)),
        );
        for f in 0..4u32 {
            let i = bone(&format!("{s}f{f}a"));
            let at = b[i].translation;
            turn(m, b, i, at, axis(l, 30.0 * wight * j(60 + f + up as u32)));
        }
        // knees bend backwards
        let (th, ft) = (bone(&format!("{s}thigh")), bone(&format!("{s}foot")));
        let (hp, an) = (b[th].translation, b[ft].translation);
        let l = (an - hp).normalize_or(-Vec3A::Y);
        let side = if s == "l" { 0.62 } else { 0.12 };
        let a = 180.0 * side * wight * g + 5.0 * wight * j(80 + th as u32);
        let r = axis(l, a);
        let keep = b[ft];
        turn(m, b, th, hp, r);
        let undo = keep.matrix3 * b[ft].matrix3.inverse();
        turn(m, b, ft, an, undo);
    }
    // the head hangs over on its long neck, and snaps round
    let (nk, hd) = (bone("neck"), bone("head"));
    let at = b[nk].translation;
    turn(
        m,
        b,
        nk,
        at,
        axis(Vec3A::Z, wight * (-14.0 + 30.0 * j(90))) * axis(Vec3A::X, wight * 14.0),
    );
    let at = b[hd].translation;
    let snap = if hash((t * 4.0) as u32 + 11) > 0.55 {
        1.0
    } else {
        0.3
    };
    turn(
        m,
        b,
        hd,
        at,
        axis(Vec3A::X, wight * (44.0 * snap + 46.0 * j(91))) * axis(Vec3A::Z, wight * 38.0 * j(92)),
    );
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
        }
    }

    /// Poses skin and skeleton for this moment.
    pub fn draw(&mut self, cast: &Cast, x: &Extra, f: &Frame, i: usize) {
        let mut body = f.fighters[i].clone();
        let m = &cast.models[body.who];
        (self.over, self.wight) = gone(f, i);
        let aim = f.hits.iter().any(|h| h.hit.kind == Kind::Smash);
        wrong(m, &mut body, self.wight, f.t, aim);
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

        let b = &f.fighters[i];
        let shown = (b.hurt * 1.15 - 0.12)
            .clamp(0.0, 1.0)
            .max(self.wight)
            .max(last.map_or(0.0, |b| 1.0 - b.1 / 0.15));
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
            ("fill", b.fill),
            ("gulp", b.gulp),
            ("hurt", b.hurt),
            ("charge", b.charge),
            ("over", self.over),
            ("wight", self.wight),
            ("time", f.t),
            ("shown", shown),
            ("facing", b.facing),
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
