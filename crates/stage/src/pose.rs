//! A pose: what an animator sets. Hands are given as directions from the shoulder, feet as places on the ground;
//! elbows and knees follow (`body.rs`). Angles in degrees, lengths in metres, in the fighter's own space (looks to +x).
use bytemuck::{Pod, Zeroable};

/// `a`: direction of the hand from the shoulder, 0 forward, 90 up, -90 down, 180 back. Goes on past 180, so a swing
/// takes the way the numbers take. `z`: turned outwards, away from the body's middle. `ext`: 1 = straight arm.
/// `sw`: elbow swung outwards about the line shoulder-hand. `bend`: wrist towards the palm. `roll`: about the forearm.
/// `grip`: 0 open hand, 1 fist.
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable, Default)]
#[repr(C)]
pub struct Arm {
    pub a: f32,
    pub z: f32,
    pub ext: f32,
    pub sw: f32,
    pub bend: f32,
    pub roll: f32,
    pub grip: f32,
}

/// Where the ball of the foot is, from the fighter's origin; `z` outwards from the middle. `heel`: raised heel (toes
/// up if negative). `yaw`: toes turned outwards. `lock` 1: stands, and stays where it is in the world.
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable, Default)]
#[repr(C)]
pub struct Leg {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub heel: f32,
    pub yaw: f32,
    pub lock: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable, Default)]
#[repr(C)]
pub struct Pose {
    /// hips, from where they are when standing straight
    pub hx: f32,
    pub hy: f32,
    pub hz: f32,
    /// hips: forward lean, turned towards the camera, tipped towards the camera
    pub lean: f32,
    pub yaw: f32,
    pub roll: f32,
    /// the back, on top of the hips: bent forward, twisted towards the camera, tipped towards the camera
    pub bend: f32,
    pub twist: f32,
    pub side: f32,
    /// the head, on its own: looks up, towards the camera, tilts
    pub look: f32,
    pub face: f32,
    pub tilt: f32,
    pub r: Arm,
    pub l: Arm,
    pub rl: Leg,
    pub ll: Leg,
    /// pole (or right sickle): direction in the picture, towards the camera, place of the right hand on it
    pub wa: f32,
    pub wz: f32,
    pub ws: f32,
    /// left sickle
    pub wa2: f32,
    /// how much the left hand holds the pole, and where
    pub hold: f32,
    pub hs: f32,
    /// squash (-) and stretch (+), about the ground or the hips when in the air
    pub sq: f32,
    /// the whole body: rolls forward about its middle, turns about the upright
    pub tum: f32,
    pub turn: f32,
    pub shrug: f32,
    /// cloak spread, 0..1
    pub wing: f32,
    /// 1 open, 0 shut
    pub eye: f32,
    /// breathing and sway, 0..1
    pub alive: f32,
}

pub const N: usize = size_of::<Pose>() / 4;

impl Pose {
    pub fn arr(&self) -> &[f32; N] {
        bytemuck::cast_ref(self)
    }
    pub fn from_arr(a: [f32; N]) -> Self {
        bytemuck::cast(a)
    }
    pub fn mix(&self, o: &Self, t: f32) -> Self {
        let (a, b) = (self.arr(), o.arr());
        Self::from_arr(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
    }
    /// Catmull-Rom through p1..p2 for uneven times.
    pub fn curve(p: [&Self; 4], t: [f32; 4], x: f32) -> Self {
        let d = (t[2] - t[1]).max(1e-4);
        let u = ((x - t[1]) / d).clamp(0.0, 1.0);
        let (u2, u3) = (u * u, u * u * u);
        Self::from_arr(std::array::from_fn(|i| {
            let v = |k: usize| p[k].arr()[i];
            let m1 = (v(2) - v(0)) / (t[2] - t[0]).max(1e-4) * d;
            let m2 = (v(3) - v(1)) / (t[3] - t[1]).max(1e-4) * d;
            (2.0 * u3 - 3.0 * u2 + 1.0) * v(1)
                + (u3 - 2.0 * u2 + u) * m1
                + (-2.0 * u3 + 3.0 * u2) * v(2)
                + (u3 - u2) * m2
        }))
    }
    /// Change some values in place, for poses made from other poses.
    pub fn with(mut self, f: impl FnOnce(&mut Self)) -> Self {
        f(&mut self);
        self
    }
    /// Lengths for a body built `k` times as large.
    pub fn sized(mut self, k: f32) -> Self {
        for v in [&mut self.hx, &mut self.hy, &mut self.hz] {
            *v *= k;
        }
        for l in [&mut self.rl, &mut self.ll] {
            l.x *= k;
            l.y *= k;
            l.z *= k;
        }
        self
    }
    /// Breathing and weight shifting on top, `t` in seconds, `rate` in breaths a second.
    pub fn breathe(mut self, t: f32, rate: f32) -> Self {
        let k = self.alive;
        if k > 0.0 {
            let w = |p: f32| ((t * rate - p) * std::f32::consts::TAU).sin() * k;
            self.hy += 0.012 * w(0.0) - 0.012 * k;
            self.bend -= 2.2 * w(0.05);
            self.shrug += 3.0 * w(0.08);
            self.look -= 1.5 * w(0.2);
            self.r.a += 3.0 * w(0.18);
            self.l.a += 3.0 * w(0.22);
            self.wa += 2.0 * w(0.25);
            self.roll += 0.8 * w(0.5);
        }
        self
    }
}

pub fn arm(a: f32, z: f32, ext: f32) -> Arm {
    Arm {
        a,
        z,
        ext,
        grip: 1.0,
        ..Arm::default()
    }
}
/// A standing foot.
pub fn on(x: f32, z: f32, heel: f32, yaw: f32) -> Leg {
    Leg {
        x,
        y: 0.0,
        z,
        heel,
        yaw,
        lock: 1.0,
    }
}
/// A foot in the air.
pub fn up(x: f32, y: f32, z: f32, heel: f32) -> Leg {
    Leg {
        x,
        y,
        z,
        heel,
        yaw: 0.0,
        lock: 0.0,
    }
}
