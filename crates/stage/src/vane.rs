//! Vane's keys: tall, upright, quick. The pole is held with the right hand behind and the left in front.
use crate::ease::smooth;
use crate::pose::{Arm, Leg, Pose, arm, on, up};

/// Neutral values that every other pose starts from.
pub fn stance() -> Pose {
    Pose {
        hy: -0.10,
        lean: 2.0,
        yaw: 42.0,
        bend: -4.0,
        twist: 12.0,
        look: -2.0,
        face: 14.0,
        r: Arm {
            sw: 20.0,
            ..arm(-122.0, 14.0, 0.80)
        },
        l: Arm {
            sw: 10.0,
            ..arm(-30.0, 0.0, 0.7)
        },
        rl: on(-0.36, 0.13, 22.0, 45.0),
        ll: on(0.30, 0.10, 0.0, 5.0),
        wa: 32.0,
        ws: -0.52,
        hs: 0.13,
        hold: 1.0,
        eye: 1.0,
        alive: 1.0,
        ..Pose::default()
    }
}
/// At ease: heels together, the pole upright beside, one hand on the hip.
pub fn poise() -> Pose {
    Pose {
        hy: -0.02,
        lean: -3.0,
        yaw: 30.0,
        bend: -8.0,
        twist: 10.0,
        side: -4.0,
        look: 6.0,
        face: 12.0,
        r: Arm {
            sw: 40.0,
            ..arm(-150.0, 10.0, 0.86)
        },
        l: Arm {
            sw: 55.0,
            bend: 30.0,
            ..arm(-72.0, 14.0, 0.66)
        },
        rl: on(-0.16, 0.10, 0.0, 40.0),
        ll: on(0.16, 0.06, 26.0, 0.0),
        wa: 72.0,
        ws: -0.35,
        hold: 0.0,
        ..stance()
    }
}
/// Right arm out for spinning the pole, in front or behind; `wa` is set by the track.
pub fn twirl(front: bool) -> Pose {
    Pose {
        hy: -0.05,
        lean: -4.0,
        yaw: if front { 50.0 } else { 20.0 },
        twist: if front { -20.0 } else { 34.0 },
        r: Arm {
            sw: 10.0,
            ..if front {
                arm(4.0, 12.0, 0.92)
            } else {
                arm(-160.0, 30.0, 0.85)
            }
        },
        l: Arm {
            grip: 0.3,
            sw: 20.0,
            ..if front {
                arm(-140.0, 26.0, 0.8)
            } else {
                arm(-20.0, 10.0, 0.8)
            }
        },
        rl: on(-0.26, 0.12, 12.0, 45.0),
        ll: on(0.26, 0.08, 0.0, 5.0),
        ws: -0.05,
        hold: 0.0,
        look: 2.0,
        ..stance()
    }
}

/// Metres of one full stride (two steps).
pub const STRIDE: f32 = 4.4;
/// The run, phase 0..1; the right foot lands at 0.
pub fn run(ph: f32, k: f32) -> Pose {
    let w = std::f32::consts::TAU;
    let s = |p: f32| ((ph - p) * w).sin();
    let c2 = ((ph * 2.0) * w).cos();
    // short contact, long flight
    let leg = |p: f32| -> Leg {
        let q = (ph - p).rem_euclid(1.0);
        let st = 0.24;
        let (x0, x1) = (0.42, 0.42 - STRIDE * st);
        if q < st {
            let u = q / st;
            Leg {
                x: x0 + (x1 - x0) * u,
                y: 0.0,
                z: 0.05,
                heel: 58.0 * smooth(0.45, 1.0, u),
                yaw: 4.0,
                lock: 1.0,
            }
        } else {
            let u = (q - st) / (1.0 - st);
            // whip up behind, knee through, reach
            let x = x1 + (x0 + 0.12 - x1) * smooth(0.12, 0.86, u) - 0.12 * smooth(0.88, 1.0, u);
            let y = 0.62 * smooth(0.0, 0.36, u) * (1.0 - smooth(0.42, 0.96, u))
                + 0.13 * smooth(0.5, 0.75, u) * (1.0 - smooth(0.85, 1.0, u));
            let heel = 58.0 + 45.0 * smooth(0.0, 0.3, u) - 118.0 * smooth(0.4, 0.92, u)
                + 15.0 * smooth(0.92, 1.0, u);
            Leg {
                x,
                y,
                z: 0.05,
                heel,
                yaw: 2.0,
                lock: 0.0,
            }
        }
    };
    Pose {
        hx: 0.05,
        hy: -0.13 - 0.055 * ((ph * 2.0 - 0.22) * w).cos(),
        lean: 24.0 * k,
        yaw: 8.0 - 16.0 * s(0.0),
        bend: 14.0 + 3.0 * c2,
        twist: 10.0 + 26.0 * s(0.02),
        look: -4.0,
        face: 6.0,
        // the pole trails behind in the right hand, the left arm pumps
        r: Arm {
            sw: 8.0,
            ..arm(-150.0 + 10.0 * s(0.2), 10.0, 0.90)
        },
        l: Arm {
            sw: 0.0,
            ..arm(-88.0 + 62.0 * s(0.23), 6.0, 0.62)
        },
        rl: leg(0.0),
        ll: leg(0.5),
        wa: 194.0 + 5.0 * s(0.3),
        ws: 0.02,
        hs: 0.13,
        eye: 1.0,
        ..Pose::default()
    }
}
/// Braced against the slide.
pub fn skid() -> Pose {
    Pose {
        hx: -0.16,
        hy: -0.34,
        lean: -20.0,
        bend: 22.0,
        yaw: 34.0,
        twist: -14.0,
        look: -4.0,
        r: arm(-168.0, 14.0, 0.95),
        l: Arm {
            grip: 0.2,
            ..arm(16.0, 20.0, 0.92)
        },
        rl: Leg {
            lock: 0.0,
            ..on(-0.42, 0.12, 30.0, 40.0)
        },
        ll: Leg {
            lock: 0.0,
            ..on(0.62, 0.08, -14.0, 0.0)
        },
        wa: 160.0,
        ws: 0.0,
        hold: 0.0,
        ..stance()
    }
}
pub fn squat() -> Pose {
    Pose {
        hy: -0.46,
        hx: -0.05,
        lean: 38.0,
        bend: 24.0,
        twist: 0.0,
        look: 22.0,
        r: arm(-168.0, 12.0, 0.95),
        l: arm(-150.0, 14.0, 0.85),
        rl: on(-0.20, 0.12, 24.0, 20.0),
        ll: on(0.20, 0.09, 12.0, 0.0),
        wa: 200.0,
        ws: 0.0,
        hold: 0.0,
        sq: -0.05,
        ..stance()
    }
}
pub fn rise() -> Pose {
    Pose {
        hy: 0.0,
        lean: 12.0,
        bend: -12.0,
        twist: 26.0,
        look: 30.0,
        r: arm(-128.0, 14.0, 0.95),
        l: Arm {
            grip: 0.3,
            ..arm(74.0, 8.0, 0.95)
        },
        rl: up(-0.28, -0.04, 0.08, 78.0),
        ll: up(0.34, 0.46, 0.08, 40.0),
        wa: 236.0,
        ws: 0.0,
        hold: 0.0,
        sq: 0.06,
        ..stance()
    }
}
/// Over the top: legs tucked, arms out like a bird.
pub fn apex() -> Pose {
    Pose {
        hy: 0.05,
        lean: 16.0,
        bend: 14.0,
        look: -8.0,
        r: arm(160.0, 24.0, 0.92),
        l: Arm {
            grip: 0.2,
            ..arm(20.0, 30.0, 0.88)
        },
        rl: up(-0.30, 0.42, 0.10, 74.0),
        ll: up(0.26, 0.50, 0.08, 38.0),
        wa: 172.0,
        ws: 0.0,
        hold: 0.0,
        ..stance()
    }
}
pub fn fall() -> Pose {
    Pose {
        hy: 0.05,
        lean: -4.0,
        bend: 12.0,
        look: -24.0,
        r: arm(142.0, 20.0, 0.95),
        l: Arm {
            grip: 0.2,
            ..arm(52.0, 26.0, 0.92)
        },
        rl: up(-0.20, 0.10, 0.10, 52.0),
        ll: up(0.24, 0.14, 0.08, 24.0),
        wa: 150.0,
        ws: 0.0,
        hold: 0.0,
        sq: 0.05,
        ..stance()
    }
}
pub fn land() -> Pose {
    Pose {
        hy: -0.52,
        lean: 30.0,
        bend: 30.0,
        look: 8.0,
        r: arm(-172.0, 22.0, 0.95),
        l: Arm {
            grip: 0.0,
            ..arm(-78.0, 12.0, 0.98)
        },
        rl: on(-0.42, 0.14, 34.0, 30.0),
        ll: on(0.30, 0.10, 0.0, 5.0),
        wa: 188.0,
        ws: 0.0,
        hold: 0.0,
        sq: -0.07,
        ..stance()
    }
}

pub fn poke_wind() -> Pose {
    Pose {
        hx: -0.26,
        hy: -0.22,
        lean: -8.0,
        yaw: 62.0,
        twist: 24.0,
        bend: 4.0,
        look: 0.0,
        r: Arm {
            sw: 50.0,
            ..arm(-172.0, 14.0, 0.85)
        },
        rl: on(-0.44, 0.13, 6.0, 45.0),
        ll: on(0.26, 0.08, 14.0, 0.0),
        wa: 3.0,
        ws: -0.60,
        hs: 0.05,
        ..stance()
    }
}
/// Between the two, so that the hand goes straight and not round.
pub fn poke_mid() -> Pose {
    Pose {
        hx: 0.10,
        hy: -0.32,
        lean: 14.0,
        yaw: 24.0,
        twist: -4.0,
        r: Arm {
            sw: 40.0,
            ..arm(-85.0, 10.0, 0.40)
        },
        l: Arm {
            grip: 0.6,
            ..arm(-60.0, 6.0, 0.6)
        },
        rl: on(-0.55, 0.12, 40.0, 30.0),
        ll: on(0.78, 0.08, -8.0, 0.0),
        wa: 2.0,
        ws: -0.58,
        hold: 0.0,
        ..stance()
    }
}
/// All in one line from the back heel to the tip.
pub fn poke_hit() -> Pose {
    Pose {
        hx: 0.42,
        hy: -0.36,
        lean: 30.0,
        yaw: -8.0,
        twist: -34.0,
        bend: 8.0,
        look: 2.0,
        face: 0.0,
        r: Arm {
            sw: 0.0,
            ..arm(2.0, 0.0, 0.99)
        },
        l: Arm {
            grip: 0.1,
            sw: 10.0,
            ..arm(-168.0, 14.0, 0.98)
        },
        rl: on(-0.55, 0.12, 52.0, 25.0),
        ll: on(0.78, 0.08, 0.0, 0.0),
        wa: 1.0,
        ws: -0.55,
        hold: 0.0,
        ..stance()
    }
}
pub fn hop_back() -> Pose {
    Pose {
        hx: -0.10,
        hy: -0.02,
        lean: -26.0,
        bend: 30.0,
        yaw: 30.0,
        twist: 10.0,
        look: -8.0,
        r: arm(-150.0, 14.0, 0.8),
        l: arm(-20.0, 10.0, 0.7),
        rl: up(-0.10, 0.22, 0.12, 50.0),
        ll: up(0.42, 0.34, 0.08, 10.0),
        wa: 62.0,
        ws: -0.4,
        hs: 0.2,
        ..stance()
    }
}
/// Coiled low, sign on the floor behind.
pub fn launch_wind() -> Pose {
    Pose {
        hx: -0.12,
        hy: -0.58,
        lean: 34.0,
        yaw: 64.0,
        twist: 34.0,
        bend: 16.0,
        look: 14.0,
        face: -4.0,
        r: Arm {
            sw: 10.0,
            ..arm(-152.0, 10.0, 0.95)
        },
        l: Arm {
            sw: 0.0,
            ..arm(-100.0, 0.0, 0.8)
        },
        rl: on(-0.50, 0.14, 28.0, 45.0),
        ll: on(0.38, 0.08, 0.0, 0.0),
        wa: -168.0,
        ws: -0.30,
        hs: -0.75,
        ..stance()
    }
}
/// On its way round, low in front of the body and towards the camera.
pub fn launch_low() -> Pose {
    Pose {
        hx: 0.02,
        hy: -0.50,
        lean: 26.0,
        yaw: 44.0,
        twist: 18.0,
        r: arm(-100.0, 22.0, 0.9),
        wa: -96.0,
        wz: 74.0,
        ws: -0.38,
        ..launch_wind()
    }
}
/// Sweeping through at the hip, the arc's fastest place.
pub fn launch_mid() -> Pose {
    Pose {
        hx: 0.14,
        hy: -0.34,
        lean: 14.0,
        yaw: 20.0,
        twist: 0.0,
        bend: 0.0,
        look: 10.0,
        r: arm(-40.0, 6.0, 0.97),
        rl: on(-0.40, 0.14, 50.0, 30.0),
        ll: on(0.42, 0.08, 0.0, 0.0),
        wa: -14.0,
        ws: -0.45,
        hs: -0.85,
        ..stance()
    }
}
/// Uncoiled to the last inch: on the toes, sign to the sky.
pub fn launch_hit() -> Pose {
    Pose {
        hx: 0.26,
        hy: 0.02,
        lean: -10.0,
        yaw: -18.0,
        twist: -26.0,
        bend: -22.0,
        look: 48.0,
        face: 10.0,
        r: Arm {
            sw: 20.0,
            ..arm(68.0, 6.0, 0.99)
        },
        rl: on(-0.14, 0.12, 56.0, 10.0),
        ll: on(0.34, 0.08, 34.0, 0.0),
        wa: 74.0,
        ws: -0.40,
        hs: -0.78,
        sq: 0.05,
        ..stance()
    }
}
pub fn launch_over() -> Pose {
    Pose {
        hy: -0.06,
        lean: -18.0,
        yaw: -30.0,
        twist: -40.0,
        bend: -20.0,
        look: 50.0,
        r: Arm {
            sw: 20.0,
            ..arm(104.0, 10.0, 0.95)
        },
        wa: 128.0,
        ..launch_hit()
    }
}

/// Air, first blow: pole swept level from behind.
pub fn air1_wind() -> Pose {
    Pose {
        hy: 0.05,
        lean: 6.0,
        yaw: 74.0,
        twist: 46.0,
        bend: 8.0,
        look: 14.0,
        face: 0.0,
        r: Arm {
            sw: 20.0,
            ..arm(-190.0, 16.0, 0.9)
        },
        l: arm(-170.0, -10.0, 0.6),
        rl: up(-0.40, 0.30, 0.10, 70.0),
        ll: up(0.26, 0.46, 0.08, 30.0),
        wa: -205.0,
        ws: -0.45,
        hs: -0.85,
        hold: 0.0,
        ..stance()
    }
}
pub fn air1_hit() -> Pose {
    Pose {
        hy: 0.05,
        lean: 14.0,
        yaw: -16.0,
        twist: -40.0,
        bend: -4.0,
        look: 16.0,
        face: 4.0,
        r: arm(12.0, 4.0, 0.99),
        l: Arm {
            grip: 0.2,
            ..arm(-184.0, 24.0, 0.95)
        },
        rl: up(-0.56, 0.42, 0.10, 84.0),
        ll: up(0.16, 0.40, 0.08, 60.0),
        wa: 14.0,
        ws: -0.55,
        hold: 0.0,
        ..stance()
    }
}
/// Second: the whole body turns like a wheel, the pole in line with it.
pub fn air2_wind() -> Pose {
    Pose {
        hy: 0.08,
        lean: 20.0,
        yaw: 40.0,
        twist: 20.0,
        bend: 44.0,
        look: -10.0,
        r: arm(-90.0, 10.0, 0.7),
        l: arm(-70.0, 10.0, 0.7),
        rl: up(-0.06, 0.62, 0.10, 60.0),
        ll: up(0.20, 0.70, 0.08, 40.0),
        wa: -60.0,
        ws: -0.35,
        hs: -0.7,
        hold: 1.0,
        ..stance()
    }
}
pub fn air2_hit() -> Pose {
    Pose {
        hy: 0.04,
        lean: 0.0,
        yaw: 20.0,
        twist: -10.0,
        bend: -26.0,
        look: 10.0,
        r: arm(40.0, 8.0, 0.99),
        l: arm(50.0, 4.0, 0.95),
        rl: up(-0.52, 0.18, 0.10, 84.0),
        ll: up(-0.20, 0.10, 0.08, 78.0),
        wa: 36.0,
        ws: -0.45,
        hs: -0.75,
        hold: 1.0,
        ..stance()
    }
}
/// Third: bent back like a bow, pole over the head.
pub fn air3_wind() -> Pose {
    Pose {
        hy: 0.05,
        lean: -26.0,
        yaw: 34.0,
        twist: 14.0,
        bend: -40.0,
        look: -4.0,
        r: Arm {
            sw: 10.0,
            ..arm(138.0, 6.0, 0.92)
        },
        rl: up(-0.40, 0.44, 0.10, 88.0),
        ll: up(-0.14, 0.62, 0.08, 80.0),
        wa: 196.0,
        ws: -0.45,
        hs: -0.80,
        hold: 1.0,
        ..stance()
    }
}
pub fn air3_mid() -> Pose {
    Pose {
        lean: 10.0,
        bend: 10.0,
        yaw: 14.0,
        twist: -10.0,
        r: arm(58.0, 6.0, 0.99),
        wa: 50.0,
        rl: up(-0.30, 0.34, 0.10, 80.0),
        ll: up(0.16, 0.50, 0.08, 50.0),
        ..air3_wind()
    }
}
pub fn air3_hit() -> Pose {
    Pose {
        hy: 0.05,
        lean: 40.0,
        yaw: -6.0,
        twist: -22.0,
        bend: 38.0,
        look: -28.0,
        r: arm(-32.0, 4.0, 0.99),
        rl: up(-0.52, 0.50, 0.10, 92.0),
        ll: up(0.34, 0.52, 0.08, 34.0),
        wa: -38.0,
        ws: -0.45,
        hs: -0.80,
        hold: 1.0,
        ..stance()
    }
}
/// Falls behind the point of the pole.
pub fn dive() -> Pose {
    Pose {
        hy: 0.05,
        lean: 44.0,
        yaw: 10.0,
        twist: -20.0,
        bend: 4.0,
        look: -20.0,
        face: 0.0,
        r: arm(-34.0, 4.0, 0.97),
        l: Arm {
            grip: 0.2,
            ..arm(150.0, 24.0, 0.95)
        },
        rl: up(-0.78, 0.60, 0.10, 104.0),
        ll: up(-0.16, 0.62, 0.08, 84.0),
        wa: -36.0,
        ws: -0.55,
        hold: 0.0,
        ..stance()
    }
}

/// Folded round a blow to the body.
pub fn hurt() -> Pose {
    Pose {
        hx: -0.22,
        hy: -0.10,
        lean: 10.0,
        yaw: 30.0,
        twist: -20.0,
        bend: 58.0,
        look: -46.0,
        r: Arm {
            grip: 0.6,
            ..arm(4.0, 24.0, 0.94)
        },
        l: Arm {
            grip: 0.0,
            ..arm(-10.0, 18.0, 0.98)
        },
        rl: up(0.10, 0.12, 0.12, 20.0),
        ll: up(0.46, 0.20, 0.08, 6.0),
        wa: 62.0,
        ws: -0.2,
        hold: 0.0,
        eye: 0.2,
        ..stance()
    }
}
/// Thrown: back arched, arms and legs left behind.
pub fn flung() -> Pose {
    Pose {
        hy: 0.05,
        lean: -34.0,
        yaw: 40.0,
        twist: 10.0,
        bend: -46.0,
        look: 58.0,
        r: Arm {
            grip: 0.7,
            ..arm(62.0, 36.0, 0.95)
        },
        l: Arm {
            grip: 0.0,
            ..arm(20.0, 40.0, 0.98)
        },
        rl: up(0.30, 0.10, 0.16, 58.0),
        ll: up(0.62, 0.44, 0.14, 30.0),
        wa: 30.0,
        ws: 0.0,
        hold: 0.0,
        eye: 0.1,
        ..stance()
    }
}
/// Hanging in the big hand by the waist.
pub fn caught() -> Pose {
    Pose {
        hy: 0.0,
        lean: 0.0,
        yaw: 60.0,
        twist: 0.0,
        bend: -30.0,
        look: 30.0,
        r: Arm {
            grip: 0.7,
            ..arm(-20.0, 30.0, 0.85)
        },
        l: Arm {
            grip: 0.0,
            ..arm(-160.0, 40.0, 0.9)
        },
        rl: up(-0.26, 0.16, 0.16, 60.0),
        ll: up(0.26, 0.30, 0.10, 40.0),
        wa: 20.0,
        ws: 0.0,
        hold: 0.0,
        eye: 0.3,
        ..stance()
    }
}
/// On the big palm over his head: bent over it backwards, everything hangs.
pub fn draped() -> Pose {
    Pose {
        yaw: 50.0,
        bend: -58.0,
        look: 60.0,
        r: Arm {
            grip: 0.7,
            ..arm(120.0, 20.0, 0.96)
        },
        l: Arm {
            grip: 0.0,
            ..arm(160.0, 30.0, 0.98)
        },
        rl: up(-0.10, 0.10, 0.14, 60.0),
        ll: up(0.22, 0.20, 0.10, 40.0),
        wa: 60.0,
        tum: -78.0,
        ..caught()
    }
}
/// Flat on the back, thrown open by the ground.
pub fn floored() -> Pose {
    Pose {
        hy: 0.0,
        lean: 0.0,
        yaw: 24.0,
        twist: 6.0,
        bend: 26.0,
        look: -20.0,
        r: Arm {
            grip: 0.6,
            ..arm(34.0, 40.0, 0.98)
        },
        l: Arm {
            grip: 0.0,
            ..arm(60.0, 30.0, 0.98)
        },
        rl: up(0.52, 0.30, 0.16, 20.0),
        ll: up(0.70, 0.62, 0.14, 0.0),
        wa: 60.0,
        ws: 0.0,
        hold: 0.0,
        tum: -90.0,
        eye: 0.0,
        ..stance()
    }
}
pub fn tuck() -> Pose {
    Pose {
        hy: 0.10,
        lean: 30.0,
        yaw: 20.0,
        twist: 0.0,
        bend: 62.0,
        look: -70.0,
        r: arm(-96.0, 14.0, 0.7),
        l: arm(-60.0, 10.0, 0.7),
        rl: up(0.10, 0.62, 0.10, 40.0),
        ll: up(0.20, 0.70, 0.08, 40.0),
        wa: 170.0,
        ws: 0.0,
        hold: 0.0,
        ..stance()
    }
}
/// Down on one knee, leaning on the pole.
pub fn kneel() -> Pose {
    Pose {
        hx: -0.06,
        hy: -0.66,
        lean: 18.0,
        yaw: 30.0,
        twist: 0.0,
        bend: 26.0,
        look: -12.0,
        r: Arm {
            sw: 20.0,
            ..arm(4.0, 10.0, 0.86)
        },
        l: Arm {
            grip: 0.6,
            sw: 30.0,
            ..arm(-66.0, 6.0, 0.78)
        },
        rl: on(-0.44, 0.14, 60.0, 10.0),
        ll: on(0.30, 0.10, 0.0, 0.0),
        wa: 84.0,
        ws: 0.08,
        hold: 0.0,
        ..stance()
    }
}
/// On his feet again, but the pole does most of the standing.
pub fn prop() -> Pose {
    Pose {
        hx: 0.02,
        hy: -0.09,
        lean: 14.0,
        yaw: 24.0,
        twist: 6.0,
        bend: 34.0,
        side: 6.0,
        look: -34.0,
        face: 16.0,
        r: Arm {
            sw: 20.0,
            ..arm(20.0, 8.0, 0.80)
        },
        l: Arm {
            grip: 0.5,
            sw: 20.0,
            ..arm(6.0, 2.0, 0.74)
        },
        rl: on(-0.22, 0.12, 0.0, 40.0),
        ll: on(0.14, 0.08, 20.0, 0.0),
        wa: 96.0,
        ws: 0.02,
        hold: 1.0,
        hs: -0.16,
        alive: 2.0,
        ..stance()
    }
}
/// About to go: one line leaning into the run, free hand ahead, the pole laid back.
pub fn ready() -> Pose {
    Pose {
        hx: 0.12,
        hy: -0.20,
        lean: 38.0,
        yaw: 26.0,
        twist: 22.0,
        bend: 4.0,
        look: 0.0,
        face: 4.0,
        r: arm(-172.0, 12.0, 0.96),
        l: Arm {
            grip: 0.1,
            ..arm(-18.0, 8.0, 0.92)
        },
        rl: on(-0.52, 0.12, 50.0, 20.0),
        ll: on(0.22, 0.08, 8.0, 0.0),
        wa: 178.0,
        ws: 0.0,
        hold: 0.0,
        ..stance()
    }
}
/// Upright in the slide, the pole rammed into the floor in front as a brake.
pub fn brake() -> Pose {
    Pose {
        hx: -0.30,
        hy: -0.20,
        lean: -16.0,
        yaw: 50.0,
        twist: 10.0,
        bend: 14.0,
        look: -6.0,
        r: Arm {
            sw: 20.0,
            ..arm(8.0, 10.0, 0.92)
        },
        l: Arm {
            sw: 10.0,
            ..arm(-22.0, 2.0, 0.94)
        },
        rl: Leg {
            lock: 0.0,
            ..on(-0.44, 0.14, 0.0, 50.0)
        },
        ll: Leg {
            lock: 0.0,
            ..on(0.34, 0.08, -16.0, 0.0)
        },
        wa: 118.0,
        ws: 0.16,
        hold: 1.0,
        hs: -0.25,
        ..stance()
    }
}
/// The light over there hurts: arm across the face, leaning into the gust.
pub fn shield() -> Pose {
    Pose {
        hx: 0.0,
        hy: -0.16,
        lean: 16.0,
        yaw: 34.0,
        twist: -14.0,
        bend: 16.0,
        look: -30.0,
        face: 30.0,
        r: arm(-140.0, 20.0, 0.94),
        l: Arm {
            grip: 0.2,
            sw: 50.0,
            ..arm(38.0, -8.0, 0.62)
        },
        rl: on(-0.50, 0.14, 20.0, 40.0),
        ll: on(0.30, 0.08, 0.0, 0.0),
        wa: 204.0,
        ws: 0.0,
        hold: 0.0,
        ..stance()
    }
}
/// Pole back over the shoulder, long step.
pub fn clash_wind() -> Pose {
    Pose {
        hx: -0.10,
        hy: -0.24,
        lean: 10.0,
        yaw: 70.0,
        twist: 40.0,
        bend: -10.0,
        look: 2.0,
        face: 0.0,
        r: Arm {
            sw: 30.0,
            ..arm(150.0, 12.0, 0.88)
        },
        wa: 166.0,
        ws: -0.35,
        hs: -0.72,
        rl: on(-0.50, 0.14, 26.0, 40.0),
        ll: on(0.46, 0.08, 0.0, 0.0),
        ..stance()
    }
}
/// Weight behind the crossed weapons.
pub fn clash_hit() -> Pose {
    Pose {
        hx: 0.30,
        hy: -0.38,
        lean: 36.0,
        yaw: 4.0,
        twist: -24.0,
        bend: 6.0,
        look: 6.0,
        face: 4.0,
        r: Arm {
            sw: 20.0,
            ..arm(24.0, 4.0, 0.86)
        },
        wa: 40.0,
        ws: -0.30,
        hs: -0.72,
        rl: on(-0.72, 0.14, 58.0, 20.0),
        ll: on(0.40, 0.08, 0.0, 0.0),
        ..stance()
    }
}
/// Pushed back, one hand on the floor.
pub fn slide() -> Pose {
    Pose {
        hx: -0.12,
        hy: -0.44,
        lean: 26.0,
        yaw: 46.0,
        twist: 10.0,
        bend: 20.0,
        look: -6.0,
        r: arm(-150.0, 14.0, 0.92),
        l: Arm {
            grip: 0.0,
            ..arm(-74.0, 6.0, 0.99)
        },
        rl: Leg {
            lock: 0.0,
            ..on(-0.62, 0.14, 30.0, 40.0)
        },
        ll: Leg {
            lock: 0.0,
            ..on(0.40, 0.10, 0.0, 0.0)
        },
        wa: 170.0,
        ws: 0.0,
        hold: 0.0,
        ..stance()
    }
}
/// Limp, spinning away.
pub fn blown() -> Pose {
    Pose {
        lean: -10.0,
        bend: 40.0,
        look: -40.0,
        r: Arm {
            grip: 0.4,
            ..arm(30.0, 50.0, 0.98)
        },
        l: Arm {
            grip: 0.0,
            ..arm(-20.0, 50.0, 0.98)
        },
        rl: up(0.52, 0.30, 0.30, 50.0),
        ll: up(0.70, 0.60, 0.22, 30.0),
        ..flung()
    }
}

pub fn all() -> Vec<(&'static str, Pose)> {
    vec![
        ("poise", poise()),
        ("stance", stance()),
        ("twirl_a", twirl(true)),
        ("twirl_b", twirl(false)),
        ("run0", run(0.0, 1.0)),
        ("run1", run(0.125, 1.0)),
        ("run2", run(0.25, 1.0)),
        ("run3", run(0.375, 1.0)),
        ("skid", skid()),
        ("squat", squat()),
        ("rise", rise()),
        ("apex", apex()),
        ("fall", fall()),
        ("land", land()),
        ("poke_wind", poke_wind()),
        ("poke_hit", poke_hit()),
        ("hop_back", hop_back()),
        ("launch_wind", launch_wind()),
        ("launch_low", launch_low()),
        ("launch_mid", launch_mid()),
        ("launch_hit", launch_hit()),
        ("launch_over", launch_over()),
        ("air1_wind", air1_wind()),
        ("air1_hit", air1_hit()),
        ("air2_wind", air2_wind()),
        ("air2_hit", air2_hit()),
        ("air3_wind", air3_wind()),
        ("air3_mid", air3_mid()),
        ("air3_hit", air3_hit()),
        ("dive", dive()),
        ("hurt", hurt()),
        ("flung", flung()),
        ("caught", caught()),
        ("draped", draped()),
        ("poke_mid", poke_mid()),
        ("floored", floored()),
        ("tuck", tuck()),
        ("kneel", kneel()),
        ("prop", prop()),
        ("ready", ready()),
        ("brake", brake()),
        ("shield", shield()),
        ("clash_wind", clash_wind()),
        ("clash_hit", clash_hit()),
        ("slide", slide()),
        ("blown", blown()),
    ]
}
