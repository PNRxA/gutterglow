//! The looks. A style is one module here plus its shaders in `godot/shaders/<name>/`; add it to `by_name`.
use godot::classes::{Camera3D, MeshInstance3D, Node3D, ShaderMaterial};
use godot::obj::Gd;
use gutterglow_stage::Vec3;
pub use gutterglow_stage::body::Shape;
use gutterglow_stage::show::{Cast, Frame, Sampling};

mod plain;
mod wight;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    /// the demo fight on the stage
    Fight,
    /// all four standing on the slab
    Lineup,
    /// key poses floating in rows, no stage
    Sheet,
    /// the wights, one after the other (`gutterglow_stage::forms`)
    Forms,
}

/// One drawn fighter: the mesh is posed and sent before `Style::frame` is called.
pub struct Figure {
    /// which of the four (`cast.models[who]`: name, colour, mark, ...)
    pub who: usize,
    /// mirrored when it looks left; its material is the style's
    pub node: Gd<MeshInstance3D>,
    pub material: Gd<ShaderMaterial>,
    /// vertices and normals in the node's space, and speed in metres a second
    pub pos: Vec<Vec3>,
    pub nrm: Vec<Vec3>,
    pub vel: Vec<Vec3>,
}

/// What a style may touch.
pub struct World<'a> {
    pub scene: Scene,
    pub cast: &'a Cast,
    /// put everything under this
    pub root: &'a mut Gd<Node3D>,
    /// already set to `frame.eye` when `frame` is called
    pub camera: &'a mut Gd<Camera3D>,
    pub figures: &'a mut Vec<Figure>,
    /// width and height of the picture
    pub size: (f32, f32),
}

pub trait Style {
    /// Drawings a second of the figures, and whether their place is held too. Cloth and effects ask `frame.t` themselves.
    fn sampling(&self) -> Sampling {
        Sampling::default()
    }
    /// Another build for `f.fighters[i]` at this moment: long arms, claws, trailing rags. Asked before the figures are posed.
    fn shape(&self, _f: &Frame, _i: usize) -> Shape {
        Shape::default()
    }
    /// The material of a figure. Called once for each.
    fn material(&mut self, who: usize, cast: &Cast) -> Gd<ShaderMaterial>;
    /// Once, after the figures exist: environment, light, stage, layers for effects.
    fn setup(&mut self, w: &mut World);
    /// Every picture: `w.figures[i]` shows `f.fighters[i]`.
    fn frame(&mut self, w: &mut World, f: &Frame);
}

pub fn by_name(n: &str) -> Option<Box<dyn Style>> {
    Some(match n {
        "plain" => Box::new(plain::Plain::default()),
        // the same with light that spreads from the chest, and stretched while overfull
        "plain-heart" => Box::new(plain::Plain {
            heart: true,
            ..Default::default()
        }),
        "wight" => Box::new(wight::Wight::default()),
        "wight-shapes" => Box::new(wight::Wight::shapes()),
        "wight-calm" => Box::new(wight::Wight::calm()),
        _ => return None,
    })
}
