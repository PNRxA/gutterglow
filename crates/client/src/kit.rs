//! Small things every style needs: vectors across, shaders, meshes made by hand.
use godot::classes::mesh::{ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::{
    ArrayMesh, Material, MeshInstance3D, Node3D, ResourceLoader, Shader, ShaderMaterial,
};
use godot::obj::{EngineBitfield, EngineEnum, NewAlloc, NewGd};
use godot::prelude::*;
use gutterglow_stage::Vec3;

pub fn v3(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}
/// Linear colour for a shader uniform declared without `source_color`.
pub fn col(c: [f32; 3]) -> Vector3 {
    Vector3::new(c[0], c[1], c[2])
}

/// `res://shaders/<path>.gdshader` as a material. Stops the program if it is not there.
pub fn shader(path: &str, params: &[(&str, Variant)]) -> Gd<ShaderMaterial> {
    let path = format!("res://shaders/{path}.gdshader");
    let s = ResourceLoader::singleton()
        .load(&path)
        .and_then(|r| r.try_cast::<Shader>().ok());
    let Some(s) = s else {
        panic!("no shader {path}")
    };
    let mut m = ShaderMaterial::new_gd();
    m.set_shader(&s);
    for (k, v) in params {
        m.set_shader_parameter(*k, v);
    }
    m
}

/// Triangles collected in Rust and sent to Godot in one go. Colours are free for the shader to use (`COLOR`).
#[derive(Default)]
pub struct Tris {
    pub v: Vec<Vector3>,
    pub n: Vec<Vector3>,
    pub c: Vec<Color>,
    pub uv: Vec<Vector2>,
    pub i: Vec<i32>,
}
impl Tris {
    pub fn clear(&mut self) {
        self.v.clear();
        self.n.clear();
        self.c.clear();
        self.uv.clear();
        self.i.clear();
    }
    pub fn vertex(&mut self, p: Vec3, n: Vec3, c: Color, uv: (f32, f32)) -> i32 {
        self.v.push(v3(p));
        self.n.push(v3(n));
        self.c.push(c);
        self.uv.push(Vector2::new(uv.0, uv.1));
        self.v.len() as i32 - 1
    }
    /// Corners in a ring; uv runs over the unit square.
    pub fn quad(&mut self, p: [Vec3; 4], c: Color) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let uv = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let k: Vec<i32> = (0..4).map(|i| self.vertex(p[i], n, c, uv[i])).collect();
        self.i.extend([k[0], k[2], k[1], k[0], k[3], k[2]]);
    }
    /// A square that faces the camera; `right` and `up` come from `Eye`.
    pub fn sprite(&mut self, at: Vec3, right: Vec3, up: Vec3, r: f32, c: Color) {
        let (x, y) = (right * r, up * r);
        self.quad([at - x - y, at + x - y, at + x + y, at - x + y], c);
    }
    /// A box from a to b.
    pub fn block(&mut self, a: Vec3, b: Vec3, c: Color) {
        let p = |x: u8, y: u8, z: u8| {
            Vec3::new(
                if x == 0 { a.x } else { b.x },
                if y == 0 { a.y } else { b.y },
                if z == 0 { a.z } else { b.z },
            )
        };
        self.quad([p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)], c);
        self.quad([p(1, 0, 0), p(0, 0, 0), p(0, 1, 0), p(1, 1, 0)], c);
        self.quad([p(0, 1, 1), p(1, 1, 1), p(1, 1, 0), p(0, 1, 0)], c);
        self.quad([p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)], c);
        self.quad([p(1, 0, 1), p(1, 0, 0), p(1, 1, 0), p(1, 1, 1)], c);
        self.quad([p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)], c);
    }
    pub fn fill(&self, m: &mut Gd<ArrayMesh>) {
        m.clear_surfaces();
        if self.i.is_empty() {
            return;
        }
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(
            ArrayType::VERTEX.ord() as usize,
            &PackedVector3Array::from(&self.v[..]).to_variant(),
        );
        a.set(
            ArrayType::NORMAL.ord() as usize,
            &PackedVector3Array::from(&self.n[..]).to_variant(),
        );
        a.set(
            ArrayType::COLOR.ord() as usize,
            &PackedColorArray::from(&self.c[..]).to_variant(),
        );
        a.set(
            ArrayType::TEX_UV.ord() as usize,
            &PackedVector2Array::from(&self.uv[..]).to_variant(),
        );
        a.set(
            ArrayType::INDEX.ord() as usize,
            &PackedInt32Array::from(&self.i[..]).to_variant(),
        );
        m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
    }
}

/// A mesh node that is filled anew every frame (or once).
pub struct Layer {
    pub node: Gd<MeshInstance3D>,
    pub mesh: Gd<ArrayMesh>,
    pub tris: Tris,
}
impl Layer {
    pub fn new(parent: &mut Gd<Node3D>, material: &Gd<impl Inherits<Material>>) -> Self {
        let mesh = ArrayMesh::new_gd();
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&mesh);
        node.set_material_override(&material.clone().upcast::<Material>());
        parent.add_child(&node);
        Self {
            node,
            mesh,
            tris: Tris::default(),
        }
    }
    /// Sends what is in `tris` and empties it.
    pub fn flush(&mut self) {
        self.tris.fill(&mut self.mesh);
        self.tris.clear();
    }
}

/// What stays the same of a fighter's mesh, ready for Godot.
pub struct Fixed {
    pub index: PackedInt32Array,
    pub uv: PackedVector2Array,
    /// part, height, along, distance from the bone
    pub c0: PackedFloat32Array,
    /// openness, seed, way from the heart, torn end
    pub c1: PackedFloat32Array,
    /// place in the rest pose (metres), 0
    pub c2: PackedFloat32Array,
}

/// Four floats in each of CUSTOM0..3.
pub fn custom_format() -> ArrayFormat {
    let four = 7u64;
    ArrayFormat::from_ord(four << 13 | four << 16 | four << 19 | four << 22)
}
