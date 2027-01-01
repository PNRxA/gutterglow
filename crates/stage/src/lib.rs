//! Gutterglow's stage without an engine: fighters' meshes and skeletons, poses, clips, the demo fight, its camera.
//!
//! Space: metres, x to the right, y up, z towards the camera; the slab's top is y = 0. A fighter is posed looking
//! along +x with its right side towards the camera, and mirrored in x to look the other way.
pub mod body;
pub mod brunt;
pub mod camera;
pub mod chain;
pub mod ease;
pub mod fight;
pub mod forms;
pub mod lineup;
pub mod mesh;
pub mod others;
pub mod pose;
pub mod raster;
pub mod show;
pub mod track;
pub mod vane;

pub use glam::{Affine3A, Mat3A, Quat, Vec2, Vec3, Vec3A, Vec4, vec2, vec3, vec3a};
