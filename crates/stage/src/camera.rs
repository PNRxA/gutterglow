//! What the camera is: an eye, a point it looks at, an opening angle.
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub pos: Vec3,
    pub at: Vec3,
    /// height of the picture, degrees
    pub fov: f32,
    /// degrees
    pub roll: f32,
}

impl Eye {
    pub fn matrix(&self, aspect: f32) -> Mat4 {
        let up = glam::Quat::from_axis_angle(
            (self.at - self.pos).normalize(),
            self.roll.to_radians(),
        ) * Vec3::Y;
        Mat4::perspective_rh(self.fov.to_radians(), aspect, 0.1, 400.0)
            * Mat4::look_at_rh(self.pos, self.at, up)
    }
    /// Size of one metre at distance one, in half pictures.
    pub fn scale(&self) -> f32 {
        1.0 / (self.fov.to_radians() * 0.5).tan()
    }
    /// Looks at `at` from the front, `h` metres high in the picture; `turn` degrees round it.
    pub fn front(at: Vec3, h: f32, turn: f32) -> Self {
        let fov = 24.0f32;
        let d = h * 0.5 / (fov.to_radians() * 0.5).tan();
        let a = turn.to_radians();
        Self { pos: at + Vec3::new(a.sin() * d, d * 0.06, a.cos() * d), at, fov, roll: 0.0 }
    }
}
