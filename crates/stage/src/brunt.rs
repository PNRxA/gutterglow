//! Brunt's keys: low, wide, heavy. Everything starts in the hips and the engine arrives last.
use crate::ease::smooth;
use crate::pose::{Arm, Leg, Pose, arm, on, up};

pub fn stance() -> Pose {
    Pose {
        hy: -0.11,
        lean: 16.0,
        yaw: 34.0,
        bend: 26.0,
        twist: 10.0,
        look: 0.0,
        face: 12.0,
        r: Arm {
            sw: 34.0,
            grip: 0.8,
            ..arm(-104.0, 16.0, 0.80)
        },
        l: Arm {
            sw: 40.0,
            bend: 20.0,
            ..arm(-54.0, 14.0, 0.70)
        },
        rl: on(-0.34, 0.24, 0.0, 40.0),
        ll: on(0.30, 0.20, 0.0, 12.0),
        eye: 1.0,
        alive: 1.0,
        ..Pose::default()
    }
}
/// Fist held up, the other hand open to meet it.
pub fn crack_wind() -> Pose {
    Pose {
        hy: -0.06,
        lean: 4.0,
        yaw: 46.0,
        bend: 8.0,
        twist: 26.0,
        look: 2.0,
        r: Arm {
            sw: 60.0,
            grip: 0.1,
            ..arm(-150.0, 30.0, 0.86)
        },
        l: Arm {
            grip: 0.0,
            sw: 30.0,
            bend: -20.0,
            ..arm(14.0, 0.0, 0.84)
        },
        ..stance()
    }
}
pub fn crack_hit() -> Pose {
    Pose {
        hy: -0.16,
        lean: 14.0,
        yaw: 38.0,
        bend: 30.0,
        twist: 0.0,
        look: -6.0,
        r: Arm {
            sw: 74.0,
            grip: 1.0,
            ..arm(-34.0, -16.0, 0.56)
        },
        l: Arm {
            grip: 0.35,
            sw: 40.0,
            bend: 70.0,
            ..arm(-34.0, -34.0, 0.78)
        },
        sq: -0.03,
        ..stance()
    }
}
/// Flexing the engine beside the head.
pub fn flex() -> Pose {
    Pose {
        hy: -0.08,
        lean: 2.0,
        yaw: 30.0,
        bend: 8.0,
        twist: 22.0,
        look: 8.0,
        r: Arm {
            sw: 20.0,
            grip: 1.0,
            bend: 20.0,
            ..arm(76.0, 30.0, 0.60)
        },
        l: Arm {
            sw: 60.0,
            ..arm(-64.0, 24.0, 0.76)
        },
        ..stance()
    }
}

/// Metres of one full stride (two steps).
pub const STRIDE: f32 = 3.1;
/// A charging gallop: shoulders rolling, the engine swinging like a clapper.
pub fn run(ph: f32, k: f32) -> Pose {
    let w = std::f32::consts::TAU;
    let s = |p: f32| ((ph - p) * w).sin();
    let leg = |p: f32| -> Leg {
        let q = (ph - p).rem_euclid(1.0);
        let st = 0.34;
        let (x0, x1) = (0.42, 0.42 - STRIDE * st);
        if q < st {
            let u = q / st;
            Leg {
                x: x0 + (x1 - x0) * u,
                y: 0.0,
                z: 0.17,
                heel: 52.0 * smooth(0.5, 1.0, u),
                yaw: 10.0,
                lock: 1.0,
            }
        } else {
            let u = (q - st) / (1.0 - st);
            let x = x1 + (x0 - x1) * smooth(0.08, 0.92, u);
            let y = 0.34 * smooth(0.0, 0.36, u) * (1.0 - smooth(0.5, 1.0, u));
            let heel = 52.0 + 26.0 * smooth(0.0, 0.3, u) - 94.0 * smooth(0.4, 0.92, u)
                + 16.0 * smooth(0.92, 1.0, u);
            Leg {
                x,
                y,
                z: 0.17,
                heel,
                yaw: 8.0,
                lock: 0.0,
            }
        }
    };
    Pose {
        hy: -0.12 - 0.05 * ((ph * 2.0 - 0.24) * w).cos(),
        lean: 30.0 * k,
        yaw: 10.0 - 18.0 * s(0.0),
        roll: 3.0 * s(0.25),
        bend: 24.0,
        twist: 8.0 + 34.0 * s(0.03),
        look: -4.0,
        face: 4.0,
        r: Arm {
            sw: 30.0,
            grip: 0.9,
            ..arm(-98.0 - 52.0 * s(0.27), 18.0, 0.90)
        },
        l: Arm {
            sw: 24.0,
            ..arm(-84.0 + 56.0 * s(0.23), 14.0, 0.64)
        },
        rl: leg(0.0),
        ll: leg(0.5),
        eye: 1.0,
        ..Pose::default()
    }
}
pub fn skid() -> Pose {
    Pose {
        hx: -0.16,
        hy: -0.24,
        lean: -12.0,
        bend: 30.0,
        yaw: 34.0,
        twist: -8.0,
        look: -4.0,
        r: Arm {
            grip: 0.6,
            sw: 20.0,
            ..arm(-128.0, 16.0, 0.95)
        },
        l: Arm {
            grip: 0.2,
            ..arm(20.0, 20.0, 0.9)
        },
        rl: Leg {
            lock: 0.0,
            ..on(-0.38, 0.22, 16.0, 40.0)
        },
        ll: Leg {
            lock: 0.0,
            ..on(0.52, 0.18, -12.0, 5.0)
        },
        ..stance()
    }
}
/// Behind the engine, only the eyes over it.
pub fn block() -> Pose {
    Pose {
        hx: -0.06,
        hy: -0.20,
        lean: 14.0,
        yaw: 8.0,
        bend: 30.0,
        twist: -34.0,
        look: 0.0,
        face: 0.0,
        r: Arm {
            sw: 64.0,
            grip: 1.0,
            bend: 10.0,
            ..arm(24.0, -14.0, 0.62)
        },
        l: Arm {
            sw: 30.0,
            ..arm(-60.0, 8.0, 0.60)
        },
        rl: on(-0.42, 0.24, 10.0, 35.0),
        ll: on(0.36, 0.20, 0.0, 5.0),
        ..stance()
    }
}
pub fn block_hit() -> Pose {
    Pose {
        hx: -0.18,
        hy: -0.24,
        lean: 4.0,
        bend: 38.0,
        r: Arm {
            sw: 66.0,
            grip: 1.0,
            bend: 10.0,
            ..arm(34.0, -14.0, 0.50)
        },
        rl: Leg {
            lock: 0.0,
            ..on(-0.48, 0.24, 20.0, 35.0)
        },
        ll: Leg {
            lock: 0.0,
            ..on(0.34, 0.20, 0.0, 5.0)
        },
        ..block()
    }
}
/// The long haymaker: engine hauled back.
pub fn hook_wind() -> Pose {
    Pose {
        hx: -0.20,
        hy: -0.26,
        lean: 2.0,
        yaw: 72.0,
        bend: 14.0,
        twist: 46.0,
        look: 2.0,
        face: -6.0,
        r: Arm {
            sw: 30.0,
            grip: 1.0,
            ..arm(-172.0, 10.0, 0.96)
        },
        l: Arm {
            grip: 0.3,
            ..arm(6.0, 6.0, 0.92)
        },
        rl: on(-0.44, 0.24, 0.0, 50.0),
        ll: on(0.40, 0.20, 18.0, 5.0),
        ..stance()
    }
}
pub fn hook_mid() -> Pose {
    Pose {
        hx: 0.14,
        hy: -0.28,
        lean: 20.0,
        yaw: 10.0,
        bend: 16.0,
        twist: -6.0,
        r: Arm {
            sw: 40.0,
            grip: 1.0,
            ..arm(-72.0, 26.0, 0.86)
        },
        l: Arm {
            ..arm(-130.0, 14.0, 0.8)
        },
        rl: on(-0.40, 0.24, 46.0, 20.0),
        ll: on(0.52, 0.20, 0.0, 5.0),
        ..stance()
    }
}
pub fn hook_hit() -> Pose {
    Pose {
        hx: 0.34,
        hy: -0.26,
        lean: 32.0,
        yaw: -28.0,
        bend: 10.0,
        twist: -40.0,
        look: 0.0,
        face: 0.0,
        r: Arm {
            sw: 30.0,
            grip: 1.0,
            ..arm(-4.0, 0.0, 0.99)
        },
        l: Arm {
            sw: 20.0,
            ..arm(-190.0, 20.0, 0.9)
        },
        rl: on(-0.48, 0.22, 56.0, 10.0),
        ll: on(0.58, 0.20, 0.0, 5.0),
        ..stance()
    }
}
/// Carried on by the weight: engine across, back open.
pub fn hook_over() -> Pose {
    Pose {
        hx: 0.40,
        hy: -0.34,
        lean: 44.0,
        yaw: -56.0,
        bend: 26.0,
        twist: -52.0,
        look: -14.0,
        r: Arm {
            sw: 20.0,
            grip: 1.0,
            ..arm(-30.0, -34.0, 0.99)
        },
        l: Arm {
            sw: 20.0,
            ..arm(-200.0, 30.0, 0.9)
        },
        rl: on(-0.30, 0.22, 60.0, 0.0),
        ..hook_hit()
    }
}

/// Lifted off by the chin.
pub fn hurt_up() -> Pose {
    Pose {
        hy: 0.05,
        lean: -26.0,
        yaw: 34.0,
        bend: -34.0,
        twist: 6.0,
        look: 66.0,
        r: Arm {
            grip: 0.3,
            ..arm(-120.0, 30.0, 0.99)
        },
        l: Arm {
            grip: 0.0,
            ..arm(-40.0, 40.0, 0.95)
        },
        rl: up(0.06, 0.02, 0.24, 56.0),
        ll: up(0.42, 0.16, 0.22, 40.0),
        eye: 0.1,
        alive: 0.0,
        ..stance()
    }
}
/// Folded in the air.
pub fn hurt_mid() -> Pose {
    Pose {
        hy: 0.05,
        hx: -0.16,
        lean: 14.0,
        yaw: 24.0,
        bend: 56.0,
        twist: -14.0,
        look: -40.0,
        r: Arm {
            grip: 0.3,
            ..arm(-30.0, 24.0, 0.99)
        },
        l: Arm {
            grip: 0.0,
            ..arm(6.0, 34.0, 0.95)
        },
        rl: up(0.30, 0.22, 0.24, 20.0),
        ll: up(0.56, 0.36, 0.22, 0.0),
        eye: 0.1,
        alive: 0.0,
        ..stance()
    }
}
pub fn hurt_side() -> Pose {
    Pose {
        lean: -10.0,
        bend: -26.0,
        twist: 34.0,
        look: 40.0,
        r: Arm {
            grip: 0.3,
            ..arm(-196.0, 30.0, 0.99)
        },
        l: Arm {
            grip: 0.0,
            ..arm(74.0, 40.0, 0.95)
        },
        rl: up(-0.20, 0.20, 0.24, 60.0),
        ll: up(0.44, 0.34, 0.22, 20.0),
        ..hurt_mid()
    }
}
/// A ball of a man, rolling over his shoulder.
pub fn tuck() -> Pose {
    Pose {
        hy: -0.02,
        lean: 40.0,
        yaw: 14.0,
        bend: 66.0,
        twist: 0.0,
        look: -80.0,
        r: Arm {
            sw: 30.0,
            grip: 1.0,
            ..arm(-60.0, 8.0, 0.52)
        },
        l: Arm {
            sw: 20.0,
            ..arm(-50.0, 8.0, 0.5)
        },
        rl: up(0.16, 0.42, 0.18, 20.0),
        ll: up(0.26, 0.50, 0.18, 20.0),
        alive: 0.0,
        ..stance()
    }
}
/// Up out of the roll, engine ploughing the floor in front.
pub fn plough() -> Pose {
    Pose {
        hx: -0.24,
        hy: -0.34,
        lean: 40.0,
        yaw: 14.0,
        bend: 30.0,
        twist: -20.0,
        look: 6.0,
        r: Arm {
            sw: 30.0,
            grip: 0.4,
            ..arm(-46.0, 8.0, 0.99)
        },
        l: Arm {
            sw: 20.0,
            ..arm(-170.0, 24.0, 0.9)
        },
        rl: Leg {
            lock: 0.0,
            ..on(-0.62, 0.24, 36.0, 30.0)
        },
        ll: Leg {
            lock: 0.0,
            ..on(0.16, 0.22, 0.0, 10.0)
        },
        ..stance()
    }
}

pub fn grab_wind() -> Pose {
    Pose {
        hx: -0.12,
        hy: -0.18,
        lean: 6.0,
        yaw: 56.0,
        bend: 16.0,
        twist: 34.0,
        look: 16.0,
        r: Arm {
            sw: 30.0,
            grip: 0.0,
            ..arm(-158.0, 20.0, 0.86)
        },
        l: Arm {
            grip: 0.0,
            ..arm(10.0, 12.0, 0.9)
        },
        rl: on(-0.40, 0.24, 0.0, 45.0),
        ll: on(0.36, 0.20, 10.0, 5.0),
        ..stance()
    }
}
/// The open hand shoots up and shuts.
pub fn grab_hit() -> Pose {
    Pose {
        hx: 0.18,
        hy: -0.10,
        lean: 14.0,
        yaw: -4.0,
        bend: 0.0,
        twist: -24.0,
        look: 24.0,
        face: 0.0,
        r: Arm {
            sw: 20.0,
            grip: 0.7,
            ..arm(38.0, 4.0, 0.99)
        },
        l: Arm {
            sw: 20.0,
            ..arm(-150.0, 20.0, 0.8)
        },
        rl: on(-0.42, 0.24, 44.0, 25.0),
        ll: on(0.42, 0.20, 0.0, 5.0),
        ..stance()
    }
}
/// Holds the prize up and looks at it.
pub fn hoist() -> Pose {
    Pose {
        hx: -0.04,
        hy: -0.08,
        lean: -8.0,
        yaw: 24.0,
        bend: -10.0,
        twist: 14.0,
        look: 44.0,
        r: Arm {
            sw: 20.0,
            grip: 0.7,
            ..arm(74.0, 6.0, 0.97)
        },
        l: Arm {
            sw: 60.0,
            ..arm(-76.0, 26.0, 0.76)
        },
        rl: on(-0.36, 0.24, 0.0, 40.0),
        ll: on(0.38, 0.20, 0.0, 12.0),
        ..stance()
    }
}
/// Overhead and bent back, on the toes, before it all comes down.
pub fn slam_wind() -> Pose {
    Pose {
        hx: -0.02,
        hy: 0.0,
        lean: -16.0,
        yaw: 44.0,
        bend: -30.0,
        twist: 26.0,
        look: 20.0,
        r: Arm {
            sw: 10.0,
            grip: 0.7,
            ..arm(122.0, 8.0, 0.98)
        },
        l: Arm {
            grip: 0.2,
            ..arm(30.0, 16.0, 0.95)
        },
        rl: on(-0.36, 0.24, 24.0, 40.0),
        ll: on(0.38, 0.20, 30.0, 5.0),
        sq: 0.05,
        ..stance()
    }
}
pub fn slam_hit() -> Pose {
    Pose {
        hx: 0.10,
        hy: -0.36,
        lean: 36.0,
        yaw: -4.0,
        bend: 38.0,
        twist: -24.0,
        look: -16.0,
        face: 0.0,
        r: Arm {
            sw: 10.0,
            grip: 0.7,
            ..arm(-34.0, 4.0, 0.99)
        },
        l: Arm {
            sw: 20.0,
            ..arm(-196.0, 24.0, 0.92)
        },
        rl: on(-0.48, 0.24, 40.0, 30.0),
        ll: on(0.52, 0.22, 0.0, 10.0),
        sq: -0.04,
        ..stance()
    }
}
/// The final charge: engine hauled behind, body wound like a spring, the free hand measuring the distance.
pub fn charge() -> Pose {
    Pose {
        hx: -0.34,
        hy: -0.44,
        lean: 14.0,
        yaw: 84.0,
        bend: 24.0,
        twist: 58.0,
        look: 12.0,
        face: -8.0,
        r: Arm {
            sw: 20.0,
            grip: 1.1,
            ..arm(-162.0, 4.0, 0.99)
        },
        l: Arm {
            grip: 0.0,
            sw: -10.0,
            ..arm(18.0, 2.0, 0.99)
        },
        rl: on(-0.62, 0.24, 0.0, 60.0),
        ll: on(0.46, 0.20, 0.0, 5.0),
        ..stance()
    }
}
pub fn smash_mid() -> Pose {
    Pose {
        hx: 0.10,
        hy: -0.44,
        lean: 22.0,
        yaw: 20.0,
        bend: 10.0,
        twist: 0.0,
        look: 14.0,
        r: Arm {
            sw: 20.0,
            grip: 1.1,
            ..arm(-74.0, 16.0, 0.84)
        },
        l: Arm {
            sw: 10.0,
            ..arm(-120.0, 10.0, 0.9)
        },
        rl: on(-0.52, 0.24, 48.0, 30.0),
        ll: on(0.56, 0.20, 0.0, 5.0),
        ..stance()
    }
}
/// The rising smash: one line from the back toe through the engine.
pub fn smash_hit() -> Pose {
    Pose {
        hx: 0.40,
        hy: -0.02,
        lean: 10.0,
        yaw: -34.0,
        bend: -14.0,
        twist: -44.0,
        look: 40.0,
        face: 0.0,
        r: Arm {
            sw: 10.0,
            grip: 1.1,
            ..arm(46.0, 0.0, 0.99)
        },
        l: Arm {
            sw: 20.0,
            ..arm(-166.0, 22.0, 0.98)
        },
        rl: on(-0.36, 0.22, 60.0, 5.0),
        ll: on(0.56, 0.20, 14.0, 5.0),
        sq: 0.07,
        ..stance()
    }
}
/// Spun up off the ground by his own blow.
pub fn smash_over() -> Pose {
    Pose {
        hy: 0.05,
        lean: -10.0,
        yaw: -60.0,
        bend: -14.0,
        twist: -56.0,
        look: 30.0,
        r: Arm {
            sw: 10.0,
            grip: 1.0,
            ..arm(108.0, 10.0, 0.98)
        },
        l: Arm {
            ..arm(-140.0, 34.0, 0.95)
        },
        rl: up(0.24, 0.30, 0.18, 40.0),
        ll: up(0.02, 0.0, 0.2, 60.0),
        alive: 0.0,
        ..stance()
    }
}
pub fn fall() -> Pose {
    Pose {
        hy: 0.05,
        lean: 10.0,
        yaw: 34.0,
        bend: 16.0,
        twist: 16.0,
        look: -20.0,
        r: Arm {
            sw: 30.0,
            grip: 0.8,
            ..arm(130.0, 24.0, 0.92)
        },
        l: Arm {
            grip: 0.2,
            ..arm(40.0, 30.0, 0.9)
        },
        rl: up(-0.24, 0.22, 0.24, 40.0),
        ll: up(0.30, 0.26, 0.22, 10.0),
        alive: 0.0,
        ..stance()
    }
}
/// Three-point landing: the engine is the third point.
pub fn land() -> Pose {
    Pose {
        hx: -0.06,
        hy: -0.42,
        lean: 40.0,
        yaw: 24.0,
        bend: 40.0,
        twist: 0.0,
        look: -6.0,
        r: Arm {
            sw: 40.0,
            grip: 1.0,
            ..arm(-66.0, 14.0, 0.90)
        },
        l: Arm {
            sw: 20.0,
            ..arm(-190.0, 30.0, 0.9)
        },
        rl: on(-0.50, 0.26, 24.0, 35.0),
        ll: on(0.36, 0.24, 0.0, 15.0),
        sq: -0.07,
        ..stance()
    }
}
pub fn squat() -> Pose {
    Pose {
        hy: -0.40,
        lean: 34.0,
        yaw: 20.0,
        bend: 36.0,
        look: 20.0,
        r: Arm {
            sw: 20.0,
            grip: 1.0,
            ..arm(-150.0, 14.0, 0.95)
        },
        l: Arm {
            ..arm(-150.0, 20.0, 0.85)
        },
        rl: on(-0.28, 0.24, 14.0, 30.0),
        ll: on(0.28, 0.22, 0.0, 10.0),
        sq: -0.05,
        ..stance()
    }
}
pub fn rise() -> Pose {
    Pose {
        hy: 0.02,
        lean: 10.0,
        bend: 2.0,
        look: 26.0,
        r: Arm {
            sw: 10.0,
            grip: 1.0,
            ..arm(60.0, 14.0, 0.95)
        },
        l: Arm {
            ..arm(-120.0, 24.0, 0.85)
        },
        rl: up(-0.22, -0.02, 0.22, 66.0),
        ll: up(0.28, 0.26, 0.20, 30.0),
        alive: 0.0,
        sq: 0.05,
        ..stance()
    }
}
/// Pulls light in: crouched, arms gathering.
pub fn gather() -> Pose {
    Pose {
        hy: -0.26,
        lean: 26.0,
        yaw: 30.0,
        bend: 44.0,
        twist: 0.0,
        look: -30.0,
        r: Arm {
            sw: 60.0,
            grip: 1.0,
            ..arm(-60.0, 10.0, 0.64)
        },
        l: Arm {
            sw: 60.0,
            ..arm(-50.0, 10.0, 0.62)
        },
        rl: on(-0.38, 0.26, 0.0, 40.0),
        ll: on(0.34, 0.24, 0.0, 20.0),
        ..stance()
    }
}
/// And lets it out: chest open, arms down and wide, howling at the sky.
pub fn roar() -> Pose {
    Pose {
        hx: 0.04,
        hy: -0.18,
        lean: -8.0,
        yaw: 40.0,
        bend: -26.0,
        twist: 8.0,
        look: 44.0,
        r: Arm {
            sw: 50.0,
            grip: 1.0,
            ..arm(-146.0, 34.0, 0.92)
        },
        l: Arm {
            sw: 40.0,
            ..arm(-28.0, 30.0, 0.88)
        },
        rl: on(-0.44, 0.28, 0.0, 45.0),
        ll: on(0.42, 0.26, 0.0, 20.0),
        ..stance()
    }
}
/// Too much light for one body: torn open to the front, on the toes, both hands clawing at the air.
pub fn burst() -> Pose {
    Pose {
        hx: 0.06,
        hy: 0.0,
        lean: -16.0,
        yaw: 58.0,
        bend: -34.0,
        twist: 14.0,
        look: 58.0,
        face: 30.0,
        tilt: 10.0,
        r: Arm {
            sw: 30.0,
            grip: 0.12,
            bend: -14.0,
            ..arm(158.0, 26.0, 0.96)
        },
        l: Arm {
            sw: 30.0,
            grip: 0.0,
            bend: -24.0,
            ..arm(16.0, 26.0, 0.98)
        },
        rl: on(-0.44, 0.28, 34.0, 45.0),
        ll: on(0.42, 0.26, 40.0, 20.0),
        sq: 0.07,
        alive: 2.4,
        ..stance()
    }
}
/// Engine to the sky, chin up: whose turn is it.
pub fn win() -> Pose {
    Pose {
        hy: -0.03,
        lean: -2.0,
        yaw: 42.0,
        bend: 0.0,
        twist: 8.0,
        look: 14.0,
        face: 30.0,
        r: Arm {
            sw: 14.0,
            grip: 1.0,
            bend: 16.0,
            ..arm(82.0, 22.0, 0.84)
        },
        l: Arm {
            sw: 70.0,
            ..arm(-74.0, 24.0, 0.70)
        },
        rl: on(-0.34, 0.24, 0.0, 45.0),
        ll: on(0.34, 0.22, 0.0, 25.0),
        ..stance()
    }
}
/// Fist on the floor, looking at you.
pub fn planted() -> Pose {
    Pose {
        hx: 0.04,
        hy: -0.24,
        lean: 26.0,
        yaw: 50.0,
        bend: 30.0,
        twist: 0.0,
        look: -2.0,
        face: 46.0,
        r: Arm {
            sw: 40.0,
            grip: 1.0,
            ..arm(-72.0, 24.0, 0.86)
        },
        l: Arm {
            sw: 70.0,
            ..arm(-70.0, 20.0, 0.72)
        },
        rl: on(-0.40, 0.26, 0.0, 45.0),
        ll: on(0.34, 0.22, 0.0, 25.0),
        sq: -0.04,
        ..stance()
    }
}
pub fn clash_wind() -> Pose {
    Pose {
        hy: -0.22,
        lean: 14.0,
        r: Arm {
            sw: 30.0,
            grip: 1.0,
            ..arm(-186.0, 14.0, 0.94)
        },
        ..hook_wind()
    }
}
pub fn clash_hit() -> Pose {
    Pose {
        hx: 0.30,
        hy: -0.26,
        lean: 34.0,
        yaw: -12.0,
        bend: 14.0,
        twist: -34.0,
        look: 6.0,
        r: Arm {
            sw: 30.0,
            grip: 1.0,
            ..arm(12.0, 2.0, 0.93)
        },
        rl: on(-0.60, 0.22, 54.0, 20.0),
        ll: on(0.42, 0.20, 0.0, 5.0),
        ..hook_hit()
    }
}

pub fn all() -> Vec<(&'static str, Pose)> {
    vec![
        ("stance", stance()),
        ("crack_wind", crack_wind()),
        ("crack_hit", crack_hit()),
        ("flex", flex()),
        ("run0", run(0.0, 1.0)),
        ("run1", run(0.125, 1.0)),
        ("run2", run(0.25, 1.0)),
        ("run3", run(0.375, 1.0)),
        ("run4", run(0.5, 1.0)),
        ("run6", run(0.75, 1.0)),
        ("skid", skid()),
        ("block", block()),
        ("block_hit", block_hit()),
        ("hook_wind", hook_wind()),
        ("hook_mid", hook_mid()),
        ("hook_hit", hook_hit()),
        ("hook_over", hook_over()),
        ("hurt_up", hurt_up()),
        ("hurt_mid", hurt_mid()),
        ("hurt_side", hurt_side()),
        ("tuck", tuck()),
        ("plough", plough()),
        ("grab_wind", grab_wind()),
        ("grab_hit", grab_hit()),
        ("hoist", hoist()),
        ("slam_wind", slam_wind()),
        ("slam_hit", slam_hit()),
        ("gather", gather()),
        ("roar", roar()),
        ("burst", burst()),
        ("clash_wind", clash_wind()),
        ("clash_hit", clash_hit()),
        ("charge", charge()),
        ("smash_mid", smash_mid()),
        ("smash_hit", smash_hit()),
        ("smash_over", smash_over()),
        ("fall", fall()),
        ("land", land()),
        ("squat", squat()),
        ("rise", rise()),
        ("win", win()),
        ("planted", planted()),
    ]
}
