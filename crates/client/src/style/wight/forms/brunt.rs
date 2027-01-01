//! Brunt: the marionette. Arms far too long, elbows up, knees back; strings from every finger, and something that pulls them.
use super::*;

pub struct Puppet;
impl Form for Puppet {
    fn shape(&self, s: &State) -> Shape {
        // the glove's fingers are as thick as arms already
        let o = Shape {
            arm: [1.12; 2],
            fore: [1.18, 1.22],
            hand: [1.0, 1.12],
            finger: [1.56, 2.0],
            neck: 1.35,
            thin: 0.86,
            cloth: 1.15,
            strips: 1.9,
            claw: 0.95,
            ..Shape::default()
        }
        .part(s.over);
        let w = Shape {
            arm: [1.42, 1.60],
            fore: [1.42, 1.72],
            hand: [1.0, 1.5],
            finger: [1.84, 2.7],
            neck: 2.6,
            head: 0.86,
            torso: 1.22,
            leg: 1.30,
            thin: 0.56,
            cloth: 1.45,
            strips: 3.0,
            reach: if s.steady { 0.55 } else { 1.0 },
            claw: 1.0,
        };
        let mut b = mix(&o, &w, s.wight);
        let j =
            |n: u32, a: f32| 1.0 + a * s.wight * jerk(s.t, 22.0, n) * hash((s.t * 5.0) as u32 + n);
        for k in 0..2 {
            b.arm[k] *= j(k as u32, 0.16);
            b.fore[k] *= j(3 + k as u32, 0.18);
            b.finger[k] *= j(6 + k as u32, 0.30);
        }
        b.neck *= j(9, 0.22);
        b
    }
    fn bones(&self, m: &Model, b: &mut Vec<Affine3A>, s: &State) {
        let bone = |n: &str| m.bone(n);
        let (wight, t, aim) = (s.wight, s.t, s.steady);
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
        for (side_, g, flip) in [("r", 1.0, 0.35), ("l", -1.0, 0.95)] {
            let (up, fo, ha) = (
                bone(&format!("{side_}uparm")),
                bone(&format!("{side_}fore")),
                bone(&format!("{side_}hand")),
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
                let i = bone(&format!("{side_}f{f}a"));
                let at = b[i].translation;
                turn(m, b, i, at, axis(l, 30.0 * wight * j(60 + f + up as u32)));
            }
            // knees bend backwards
            let (th, ft) = (
                bone(&format!("{side_}thigh")),
                bone(&format!("{side_}foot")),
            );
            let (hp, an) = (b[th].translation, b[ft].translation);
            let l = (an - hp).normalize_or(-Vec3A::Y);
            let side = if side_ == "l" { 0.62 } else { 0.12 };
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
            axis(Vec3A::X, wight * (44.0 * snap + 46.0 * j(91)))
                * axis(Vec3A::Z, wight * 38.0 * j(92)),
        );
    }
    fn strings(&self) -> bool {
        true
    }
    fn loose(&self) -> f32 {
        1.0
    }
}
