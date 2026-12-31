//! How one key arrives from the key before it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ease {
    Lin,
    /// slow start: gathers speed until it hits
    In,
    /// sudden start, long settling
    Out,
    /// harder than `Out`: most of the way in the first third
    Snap,
    InOut,
    /// goes past the key by this share and comes back
    Back(f32),
    /// passes through without stopping (a curve through the neighbours)
    Thru,
}

impl Ease {
    pub fn at(self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);
        match self {
            Self::Lin | Self::Thru => x,
            Self::In => x * x * (0.4 + 0.6 * x),
            Self::Out => 1.0 - (1.0 - x).powi(3),
            Self::Snap => 1.0 - (1.0 - x).powi(5),
            Self::InOut => x * x * (3.0 - 2.0 * x),
            Self::Back(s) => {
                // damped swing around 1
                let e = (-5.5 * x).exp();
                let w = 1.0 - e * (x * 7.0).cos();
                let end = 1.0 - (-5.5f32).exp() * 7.0f32.cos();
                let base = 1.0 - (1.0 - x).powi(3);
                base + (w / end - base) * (s * 8.0).min(1.0)
            }
        }
    }
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Repeatable 0..1 from a number.
pub fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x = (x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
    ((x ^ (x >> 16)) & 0xff_ffff) as f32 / 16_777_216.0
}
