//! Imago and Fray do not fight in the demo; they have a stance, an attack and a leap for the line-up.
use crate::pose::{Arm, Pose, arm, on, up};

pub mod imago {
    use super::*;
    pub fn stance() -> Pose {
        Pose {
            hy: -0.08,
            lean: 14.0,
            yaw: 34.0,
            bend: 14.0,
            twist: 8.0,
            look: -4.0,
            face: 16.0,
            tilt: 8.0,
            r: Arm {
                sw: 40.0,
                ..arm(-128.0, 34.0, 0.92)
            },
            l: Arm {
                sw: 30.0,
                ..arm(-34.0, 24.0, 0.94)
            },
            rl: on(-0.17, 0.10, 24.0, 40.0),
            ll: on(0.16, 0.08, 0.0, 8.0),
            wa: 196.0,
            wa2: 24.0,
            wing: 0.28,
            eye: 1.0,
            alive: 1.0,
            ..Pose::default()
        }
    }
    /// Wings open, both sickles up.
    pub fn flare() -> Pose {
        Pose {
            hy: -0.04,
            lean: -10.0,
            bend: -18.0,
            twist: 0.0,
            look: 10.0,
            r: Arm {
                sw: 10.0,
                ..arm(140.0, 30.0, 0.96)
            },
            l: Arm {
                sw: 10.0,
                ..arm(44.0, 26.0, 0.96)
            },
            rl: on(-0.12, 0.09, 50.0, 30.0),
            ll: up(0.18, 0.26, 0.07, 50.0),
            wa: 118.0,
            wa2: 62.0,
            wing: 1.0,
            ..stance()
        }
    }
    pub fn slash() -> Pose {
        Pose {
            hx: 0.14,
            hy: -0.20,
            lean: 40.0,
            yaw: -10.0,
            bend: 12.0,
            twist: -30.0,
            look: 0.0,
            tilt: 0.0,
            r: arm(-6.0, 4.0, 0.99),
            l: arm(-196.0, 24.0, 0.96),
            rl: on(-0.36, 0.09, 56.0, 20.0),
            ll: on(0.30, 0.08, 0.0, 0.0),
            wa: 16.0,
            wa2: 170.0,
            wing: 0.7,
            ..stance()
        }
    }
    pub fn leap() -> Pose {
        Pose {
            lean: 34.0,
            bend: 10.0,
            look: 0.0,
            r: arm(-190.0, 30.0, 0.95),
            l: arm(6.0, 24.0, 0.95),
            rl: up(-0.32, 0.22, 0.08, 84.0),
            ll: up(0.10, 0.34, 0.07, 60.0),
            wing: 1.0,
            ..stance()
        }
    }
    pub fn all() -> Vec<(&'static str, Pose)> {
        vec![
            ("stance", stance()),
            ("flare", flare()),
            ("slash", slash()),
            ("leap", leap()),
        ]
    }
}

pub mod fray {
    use super::*;
    pub fn stance() -> Pose {
        Pose {
            hx: -0.04,
            hy: -0.16,
            lean: 26.0,
            yaw: 30.0,
            bend: 26.0,
            twist: 6.0,
            look: -4.0,
            face: 10.0,
            r: Arm {
                sw: 40.0,
                ..arm(-14.0, 22.0, 0.80)
            },
            l: Arm {
                grip: 0.35,
                sw: 40.0,
                ..arm(-112.0, 24.0, 0.78)
            },
            rl: on(-0.28, 0.13, 0.0, 30.0),
            ll: on(0.24, 0.11, 0.0, 5.0),
            eye: 1.0,
            alive: 1.0,
            ..Pose::default()
        }
    }
    pub fn lash() -> Pose {
        Pose {
            hx: 0.20,
            hy: -0.24,
            lean: 34.0,
            yaw: -10.0,
            bend: 6.0,
            twist: -30.0,
            look: 4.0,
            r: arm(8.0, 4.0, 0.99),
            l: Arm {
                grip: 0.0,
                ..arm(-190.0, 24.0, 0.95)
            },
            rl: on(-0.52, 0.12, 30.0, 20.0),
            ll: on(0.44, 0.10, 0.0, 0.0),
            ..stance()
        }
    }
    pub fn coil() -> Pose {
        Pose {
            hx: -0.10,
            hy: -0.34,
            lean: 30.0,
            yaw: 60.0,
            bend: 34.0,
            twist: 30.0,
            look: 0.0,
            r: Arm {
                sw: 20.0,
                ..arm(142.0, 20.0, 0.92)
            },
            l: Arm {
                grip: 0.2,
                ..arm(-20.0, 10.0, 0.9)
            },
            rl: on(-0.40, 0.14, 0.0, 40.0),
            ll: on(0.30, 0.10, 0.0, 0.0),
            ..stance()
        }
    }
    pub fn leap() -> Pose {
        Pose {
            hy: 0.0,
            lean: 30.0,
            bend: -4.0,
            look: 6.0,
            r: arm(120.0, 20.0, 0.96),
            l: Arm {
                grip: 0.0,
                ..arm(10.0, 20.0, 0.95)
            },
            rl: up(-0.44, 0.24, 0.12, 40.0),
            ll: up(0.36, 0.42, 0.10, 0.0),
            ..stance()
        }
    }
    pub fn all() -> Vec<(&'static str, Pose)> {
        vec![
            ("stance", stance()),
            ("coil", coil()),
            ("lash", lash()),
            ("leap", leap()),
        ]
    }
}
