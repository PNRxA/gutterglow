//! What `tools/wight/build.py` made for a fighter: atlas, textures, skeleton, threads.
use std::collections::HashMap;

use godot::classes::{FileAccess, Image, ImageTexture};
use godot::obj::Gd;
use gutterglow_stage::mesh::Model;
use gutterglow_stage::{Affine3A, Vec3, Vec3A};

pub struct Extra {
    /// corner of the atlas -> vertex of the model
    pub map: Vec<u32>,
    pub uv: Vec<f32>,
    pub tris: Vec<i32>,
    bpos: Vec<Vec3A>,
    bnrm: Vec<Vec3A>,
    bweight: Vec<[f32; 4]>,
    bbone: Vec<[u32; 4]>,
    /// 0 trunk .. 1 limbs, along
    pub bkind: Vec<[f32; 4]>,
    pub btris: Vec<i32>,
    /// veins as rows of vertices, from the heart outwards, the longest first
    pub threads: Vec<Vec<u32>>,
    /// bones of the finger ends and the tips in the rest pose: right index .. thumb, left index .. thumb
    pub tips: [(usize, Vec3A); 10],
    pub a: Gd<ImageTexture>,
    pub b: Gd<ImageTexture>,
}

fn texture(path: &str) -> Gd<ImageTexture> {
    let Some(mut i) = Image::load_from_file(path) else {
        panic!("no picture {path}")
    };
    i.generate_mipmaps();
    // a game would compress these: a quarter of the memory
    match ImageTexture::create_from_image(&i) {
        Some(t) => t,
        None => panic!("no texture {path}"),
    }
}

impl Extra {
    pub fn load(m: &Model) -> Self {
        let base = format!("res://assets/wight/{}", m.name);
        let b = FileAccess::get_file_as_bytes(&format!("{base}.wgt")).to_vec();
        assert!(
            b.len() > 8 && &b[..4] == b"WGT1",
            "{base}.wgt: run tools/wight/build.py"
        );
        let n = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
        let h: serde_json::Value = serde_json::from_slice(&b[8..8 + n]).unwrap_or_default();
        assert_eq!(
            h["verts"].as_u64(),
            Some(m.pos.len() as u64),
            "{base}.wgt belongs to another mesh: run tools/wight/build.py"
        );
        let mut at = 8 + n;
        let mut words = |k: &str| -> Vec<u32> {
            let c = h["counts"][k].as_u64().unwrap_or(0) as usize;
            let r = b[at..at + c * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
                .collect();
            at += c * 4;
            r
        };
        let f = |v: Vec<u32>| -> Vec<f32> { v.into_iter().map(f32::from_bits).collect() };
        let three = |v: Vec<f32>| -> Vec<Vec3A> {
            v.as_chunks::<3>()
                .0
                .iter()
                .map(|c| Vec3A::new(c[0], c[1], c[2]))
                .collect()
        };
        let four = |v: Vec<f32>| -> Vec<[f32; 4]> {
            v.as_chunks::<4>()
                .0
                .iter()
                .map(|c| [c[0], c[1], c[2], c[3]])
                .collect()
        };
        let int = |v: Vec<u32>| -> Vec<i32> { v.into_iter().map(|x| x as i32).collect() };
        let map = words("map");
        let uv = f(words("uv"));
        let tris = int(words("tris"));
        let (bpos, bnrm) = (three(f(words("bpos"))), three(f(words("bnrm"))));
        let bweight = four(f(words("bweight")));
        let bbone = words("bbone")
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect();
        let bkind = four(f(words("bkind")));
        // Godot's front faces run the other way round
        let btris = int(words("btris"))
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|t| [t[0], t[2], t[1]])
            .collect();
        let len = words("tlen");
        let all = words("tvert");
        let mut k = 0;
        let threads = len
            .iter()
            .map(|l| {
                k += *l as usize;
                all[k - *l as usize..k].to_vec()
            })
            .collect();
        let mut far: HashMap<usize, (f32, Vec3A)> = HashMap::new();
        for (p, w) in m.pos.iter().zip(m.bone.iter().zip(&m.weight)) {
            if w.1[0] < 0.6 {
                continue;
            }
            let (b, p) = (w.0[0] as usize, Vec3A::from_array(*p));
            let d = p.distance(m.rest(b));
            let e = far.entry(b).or_insert((0.0, p));
            if d > e.0 {
                *e = (d, p);
            }
        }
        let mut tips = [(0, Vec3A::ZERO); 10];
        for (s, c) in ["r", "l"].iter().enumerate() {
            for (i, f) in ["f0b", "f1b", "f2b", "f3b", "thb"].iter().enumerate() {
                let b = m.bone(&format!("{c}{f}"));
                tips[s * 5 + i] = (b, far.get(&b).map_or(m.rest(b), |x| x.1));
            }
        }
        Self {
            map,
            uv,
            tris,
            bpos,
            bnrm,
            bweight,
            bbone,
            bkind,
            btris,
            threads,
            tips,
            a: texture(&format!("{base}_a.webp")),
            b: texture(&format!("{base}_b.webp")),
        }
    }

    /// The skeleton for skin matrices.
    pub fn bones(&self, m: &[Affine3A], pos: &mut Vec<Vec3>, nrm: &mut Vec<Vec3>) {
        pos.clear();
        nrm.clear();
        for i in 0..self.bpos.len() {
            let (mut a, mut b) = (Vec3A::ZERO, Vec3A::ZERO);
            for k in 0..4 {
                let w = self.bweight[i][k];
                if w > 0.0 {
                    let t = &m[self.bbone[i][k] as usize];
                    a += w * t.transform_point3a(self.bpos[i]);
                    b += w * (t.matrix3 * self.bnrm[i]);
                }
            }
            pos.push(a.into());
            nrm.push(b.normalize_or_zero().into());
        }
    }
}
