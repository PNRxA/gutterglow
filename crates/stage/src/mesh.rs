//! Fighter models as `tools/meshgen` writes them (`.ggf`), and skinning on the processor.
use glam::{Affine3A, Vec3, Vec3A};
use serde::Deserialize;

/// What a piece of the mesh is; the first number of `Model::a0`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Part {
    Body,
    Head,
    Hand,
    Cloth,
    Weapon,
    Scrap,
    Eyes,
    Mark,
    Gear,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub parent: i32,
    pub pos: [f32; 3],
}

/// A row of bones that hangs and swings.
#[derive(Deserialize, Clone, Debug)]
pub struct ChainInfo {
    pub name: String,
    pub first: usize,
    pub count: usize,
    pub parent: String,
    pub stiff: f32,
    pub drag: f32,
    pub gravity: f32,
    pub lift: f32,
    pub radius: f32,
    /// where the chain points when `Pose::wing` is 1
    #[serde(default)]
    pub wing: Option<[f32; 3]>,
    /// chains of the same sheet are sewn together
    #[serde(default)]
    pub sheet: Option<String>,
}

#[derive(Deserialize)]
struct Head {
    name: String,
    height: f32,
    verts: usize,
    tris: usize,
    bones: Vec<Bone>,
    chains: Vec<ChainInfo>,
    color: [f32; 3],
    color2: [f32; 3],
    heart: [f32; 3],
    mark: String,
    grip: [f32; 2],
    size: f32,
}

/// One fighter in its rest pose.
pub struct Model {
    pub name: String,
    /// rest height; `a0[1]` is y divided by this
    pub height: f32,
    /// its light, linear
    pub color: [f32; 3],
    /// the light that mixes in: violet, gold, blood red, teal
    pub color2: [f32; 3],
    /// where the light sits, in the rest pose
    pub heart: [f32; 3],
    pub mark: String,
    /// where the right and the left hand hold the pole
    pub grip: [f32; 2],
    /// built this much larger than its poses are written for, see `Pose::sized`
    pub size: f32,
    pub bones: Vec<Bone>,
    pub chains: Vec<ChainInfo>,
    pub pos: Vec<[f32; 3]>,
    pub nrm: Vec<[f32; 3]>,
    pub bone: Vec<[u32; 4]>,
    pub weight: Vec<[f32; 4]>,
    /// part id, height in the body 0..1, distance along the limb 0..1, distance from the bone in metres
    pub a0: Vec<[f32; 4]>,
    /// openness (1 = free, 0 = deep crease), a seed, way from the heart (0 chest, 1 every end, weapons to 1.3),
    /// torn end (0 whole cloth, 1 tip of a strip)
    pub a1: Vec<[f32; 4]>,
    /// ribbons: along, across; zero elsewhere
    pub uv: Vec<[f32; 2]>,
    pub tris: Vec<[u32; 3]>,
}

fn take<T: bytemuck::Pod>(b: &mut &[u8], n: usize) -> Vec<T> {
    let (a, rest) = b.split_at(n * size_of::<T>());
    *b = rest;
    bytemuck::allocation::pod_collect_to_vec(a)
}

impl Model {
    pub fn parse(b: &[u8]) -> Result<Self, String> {
        if b.len() < 8 || &b[..4] != b"GGF2" {
            return Err("not a .ggf".into());
        }
        let n = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
        let h: Head = serde_json::from_slice(&b[8..8 + n]).map_err(|e| e.to_string())?;
        let mut r = &b[8 + n..];
        let v = h.verts;
        if r.len() != v * (12 + 12 + 16 + 16 + 16 + 8 + 16) + h.tris * 12 {
            return Err(format!("{}: wrong length", h.name));
        }
        let (pos, nrm, weight) = (take(&mut r, v), take(&mut r, v), take(&mut r, v));
        let (a0, a1, uv) = (take(&mut r, v), take(&mut r, v), take(&mut r, v));
        let (bone, tris) = (take(&mut r, v), take(&mut r, h.tris));
        Ok(Self {
            name: h.name,
            height: h.height,
            color: h.color,
            color2: h.color2,
            heart: h.heart.map(|x| x * h.size),
            mark: h.mark,
            grip: h.grip,
            size: h.size,
            bones: h.bones,
            chains: h.chains,
            pos,
            nrm,
            bone,
            weight,
            a0,
            a1,
            uv,
            tris,
        })
    }

    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        Self::parse(&std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?)
    }

    pub fn bone(&self, name: &str) -> usize {
        match self.bones.iter().position(|b| b.name == name) {
            Some(i) => i,
            None => panic!("{} has no bone {name}", self.name),
        }
    }

    pub fn rest(&self, i: usize) -> Vec3A {
        Vec3A::from_array(self.bones[i].pos)
    }

    /// Vertices and normals for skin matrices (bone now times inverse rest).
    pub fn skin(&self, m: &[Affine3A], pos: &mut Vec<Vec3>, nrm: &mut Vec<Vec3>) {
        pos.clear();
        nrm.clear();
        for i in 0..self.pos.len() {
            let (p, n) = (
                Vec3A::from_array(self.pos[i]),
                Vec3A::from_array(self.nrm[i]),
            );
            let (mut a, mut b) = (Vec3A::ZERO, Vec3A::ZERO);
            for k in 0..4 {
                let w = self.weight[i][k];
                if w > 0.0 {
                    let t = &m[self.bone[i][k] as usize];
                    a += w * t.transform_point3a(p);
                    b += w * (t.matrix3 * n);
                }
            }
            pos.push(a.into());
            nrm.push(b.normalize_or_zero().into());
        }
    }
}
