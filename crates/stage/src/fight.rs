//! The demo fight, written like a dance: who does what when. Times are action time; `Clock` lays hit stop and slow
//! motion over it.
use crate::ease::{Ease, hash};
use crate::pose::Pose;
use crate::track::{Cut, Go, Track};
use crate::{brunt as b, vane as v};
use glam::{Vec3, vec3};

pub const VANE: usize = 0;
pub const BRUNT: usize = 1;
/// Half the width of the main slab; its top is y = 0.
pub const EDGE: f32 = 8.0;
/// Pass-through platforms: middle x, y of the top, half width.
pub const PLATFORMS: [(f32, f32, f32); 2] = [(-4.7, 3.95, 1.6), (4.7, 3.95, 1.6)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// stopped by the engine
    Block,
    Hit,
    Launcher,
    /// somebody is thrown on the ground
    Slam,
    Grab,
    /// weapon on weapon, the long freeze
    Clash,
    /// the last one
    Smash,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// action time
    pub t: f32,
    pub kind: Kind,
    pub attacker: usize,
    pub victim: usize,
    pub pos: Vec3,
    /// where the victim goes
    pub dir: Vec3,
    /// 0..1
    pub power: f32,
    /// hit stop, seconds
    pub stop: f32,
    pub blocked: bool,
}

/// A bit of light lying, flying or being swallowed.
#[derive(Clone, Copy, Debug)]
pub struct Mote {
    pub id: u32,
    /// action time
    pub born: f32,
    pub from: Option<usize>,
    pub p: Vec3,
    pub v: Vec3,
    /// hangs in the air instead of falling
    pub hover: bool,
    pub life: f32,
    /// by whom and when
    pub taken: Option<(usize, f32)>,
    pub size: f32,
}
impl Mote {
    /// Where it is when nobody pulls.
    pub fn free(&self, t: f32) -> Vec3 {
        let d = (t - self.born).max(0.0);
        let o = hash(self.id) * 6.0;
        if self.hover {
            let k = 1.0 - (-d * 5.0).exp();
            return self.p
                + self.v * (k * 0.2)
                + vec3(0.05 * (t * 1.7 + o).sin(), 0.10 * (t * 2.3 + o).sin(), 0.0);
        }
        let (mut p, mut v, h) = (self.p, self.v, 1.0 / 120.0);
        for _ in 0..(d / h) as usize {
            v.y -= 17.0 * h;
            v *= 1.0 - 0.9 * h;
            p += v * h;
            if p.y < 0.22 && v.y < 0.0 && p.x.abs() < EDGE {
                p.y = 0.22;
                v = vec3(v.x * 0.6, -v.y * 0.5, v.z * 0.5);
            }
        }
        p + vec3(0.0, 0.05 * (t * 3.0 + o).sin(), 0.0)
    }
}

/// Something one could hear.
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub t: f32,
    pub kind: &'static str,
    pub fighter: usize,
    pub power: f32,
    pub at: Vec3,
    pub dur: Option<f32>,
}
impl Event {
    pub fn new(t: f32, kind: &'static str, fighter: usize, power: f32, at: Vec3) -> Self {
        Self {
            t,
            kind,
            fighter,
            power,
            at,
            dur: None,
        }
    }
}

/// Action time against video time.
#[derive(Default)]
pub struct Clock {
    /// action time, video time, speed from here on
    knots: Vec<(f32, f32, f32)>,
}
/// Hit stop is not quite still.
const CREEP: f32 = 0.03;
impl Clock {
    /// `slow`: from, to (action time), speed.
    pub fn new(stops: &[(f32, f32)], slow: &[(f32, f32, f32)]) -> Self {
        let mut spans: Vec<(f32, f32, f32)> = stops
            .iter()
            .map(|(t, d)| (*t, *t + d * CREEP, CREEP))
            .collect();
        spans.extend_from_slice(slow);
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut knots = vec![(0.0, 0.0, 1.0)];
        for (a, b, s) in spans {
            let (pa, pr, ps) = knots[knots.len() - 1];
            assert!(a >= pa, "time spans overlap at {a}");
            let r = pr + (a - pa) / ps;
            knots.push((a, r, s));
            knots.push((b, r + (b - a) / s, 1.0));
        }
        Self { knots }
    }
    pub fn action(&self, real: f32) -> f32 {
        let k = self
            .knots
            .iter()
            .rev()
            .find(|k| k.1 <= real)
            .unwrap_or(&self.knots[0]);
        k.0 + (real - k.1) * k.2
    }
    pub fn real(&self, action: f32) -> f32 {
        let k = self
            .knots
            .iter()
            .rev()
            .find(|k| k.0 < action)
            .unwrap_or(&self.knots[0]);
        k.1 + (action - k.0) / k.2
    }
}

/// A wish of the camera: from, to (action time), how it blends in and out (video seconds), what it looks at.
#[derive(Clone, Copy)]
pub struct Shot {
    pub t0: f32,
    pub t1: f32,
    pub blend: f32,
    pub on: Focus,
    /// metres from top to bottom of the picture
    pub height: f32,
    /// degrees round the stage, degrees tilted
    pub turn: f32,
    pub roll: f32,
}
#[derive(Clone, Copy)]
pub enum Focus {
    Fighter(usize, Vec3),
    Both(Vec3),
    Place(Vec3),
}

pub struct Fight {
    pub tracks: [Track; 2],
    pub clock: Clock,
    pub hits: Vec<Hit>,
    pub motes: Vec<Mote>,
    pub events: Vec<Event>,
    /// time and change
    pub fills: [Vec<(f32, f32)>; 2],
    pub start_fill: [f32; 2],
    pub shots: Vec<Shot>,
    /// light beyond the brim: from, to, how much
    pub over: [Vec<(f32, f32, f32)>; 2],
    /// the winner's transformation: he strikes a pose and holds it
    pub change: (f32, f32),
    /// the big smash is being charged
    pub charge: (f32, f32),
    /// time and place of the blast at the border
    pub ko: (f32, Vec3),
    pub end: f32,
}

struct Write {
    f: Fight,
    slow: Vec<(f32, f32, f32)>,
}

impl Write {
    fn say(&mut self, t: f32, kind: &'static str, who: usize, power: f32) {
        let at = self.f.tracks[who].root(t) + vec3(0.0, 1.0, 0.0);
        self.f.events.push(Event::new(t, kind, who, power, at));
    }
    #[allow(clippy::too_many_arguments)]
    fn hit(
        &mut self,
        t: f32,
        kind: Kind,
        attacker: usize,
        off: Vec3,
        dir: Vec3,
        power: f32,
        stop: f32,
    ) {
        let victim = 1 - attacker;
        let pos = self.f.tracks[victim].root(t) + off;
        self.strike(t, kind, attacker, pos, dir, power, stop);
    }
    #[allow(clippy::too_many_arguments)]
    fn strike(
        &mut self,
        t: f32,
        kind: Kind,
        attacker: usize,
        pos: Vec3,
        dir: Vec3,
        power: f32,
        stop: f32,
    ) {
        let victim = 1 - attacker;
        let blocked = kind == Kind::Block;
        self.f.hits.push(Hit {
            t,
            kind,
            attacker,
            victim,
            pos,
            dir: dir.normalize(),
            power,
            stop,
            blocked,
        });
        let name = match kind {
            Kind::Block => "block",
            Kind::Hit => "hit",
            Kind::Launcher => "launcher",
            Kind::Slam => "slam",
            Kind::Grab => "grab",
            Kind::Clash => "clash",
            Kind::Smash => "smash",
        };
        self.f
            .events
            .push(Event::new(t, name, attacker, power, pos));
        self.f.events.push(Event {
            dur: Some(stop),
            ..Event::new(t, "hitstop", attacker, power, pos)
        });
    }
    /// Light knocked out of somebody; `taken` says who gets each and when.
    fn spill(
        &mut self,
        t: f32,
        who: usize,
        pos: Vec3,
        dir: Vec3,
        loss: f32,
        taken: &[Option<(usize, f32)>],
    ) {
        self.f.fills[who].push((t, -loss));
        for (i, k) in taken.iter().enumerate() {
            let id = self.f.motes.len() as u32;
            let r = |n: u32| hash(id * 5 + n) - 0.5;
            let v = dir.normalize_or_zero() * (4.0 + 5.0 * hash(id * 5 + 9))
                + vec3(r(1) * 7.0, 3.0 + r(2) * 5.0, r(3) * 2.5);
            self.f.motes.push(Mote {
                id,
                born: t + 0.004 * i as f32,
                from: Some(who),
                p: pos,
                v,
                hover: false,
                life: 1.6 + r(4) * 0.6,
                taken: *k,
                size: 0.075 + 0.03 * hash(id * 5 + 7),
            });
            if let Some((f, at)) = *k {
                self.gain(at, f, 0.035);
            }
        }
        self.f
            .events
            .push(Event::new(t, "spill", who, (loss * 5.0).min(1.0), pos));
    }
    fn gain(&mut self, t: f32, who: usize, d: f32) {
        self.f.fills[who].push((t, d));
        let at = self.f.tracks[who].root(t) + vec3(0.0, 1.2, 0.0);
        self.f.events.push(Event::new(t, "pickup", who, 0.5, at));
    }
    fn mote(&mut self, born: f32, p: Vec3, taken: Option<(usize, f32)>, gain: f32) {
        let id = self.f.motes.len() as u32;
        self.f.motes.push(Mote {
            id,
            born,
            from: None,
            p,
            v: vec3(0.0, 0.8, 0.0),
            hover: true,
            life: 5.0,
            taken,
            size: 0.12 + 0.03 * hash(id + 77),
        });
        if let Some((f, t)) = taken {
            self.gain(t, f, gain);
        }
    }
}

fn unlocked(p: Pose) -> Pose {
    p.with(|p| {
        p.rl.lock = 0.0;
        p.ll.lock = 0.0;
    })
}

impl Fight {
    #[allow(clippy::too_many_lines)]
    pub fn script() -> Self {
        use Ease::{Back, In, InOut, Lin, Out, Snap, Thru};
        let mut a = Track::new(-4.6, 1.0, 1.0); // Vane
        let mut z = Track::new(4.4, -1.0, 1.17); // Brunt

        // ---- 1. Opening ------------------------------------------------------------------------------------------
        a.key(0.0, v::poise(), Lin).key(
            0.42,
            v::poise().with(|p| {
                p.hy -= 0.05;
                p.wa = 84.0;
                p.look = 0.0;
            }),
            InOut,
        );
        a.key(
            0.62,
            Pose {
                wa: 30.0,
                ..v::twirl(true)
            },
            In,
        );
        a.key(
            0.86,
            Pose {
                wa: -190.0,
                ..v::twirl(true)
            },
            Thru,
        );
        a.key(
            1.08,
            Pose {
                wa: -420.0,
                ..v::twirl(false)
            },
            Thru,
        );
        a.key(
            1.32,
            Pose {
                wa: -680.0,
                ..v::twirl(false)
            },
            Thru,
        );
        a.key(
            1.56,
            Pose {
                wa: -930.0,
                ..v::twirl(true)
            },
            Thru,
        );
        a.wound(-1080.0);
        a.key(
            1.74,
            v::stance().with(|p| {
                p.hy = -0.26;
                p.lean = 10.0;
                p.wa = 18.0;
                p.ll.x = 0.36;
            }),
            Out,
        );
        a.key(2.10, v::stance().with(|p| p.ll.x = 0.36), InOut)
            .drift(2.45, 0.05);
        a.cut(0.66, 1.72, Cut::Swing);
        // sees the light
        a.key(
            2.64,
            v::stance().with(|p| {
                p.look = 14.0;
                p.lean = -5.0;
                p.hy = -0.05;
                p.wa = 52.0;
                p.ll.x = 0.36;
            }),
            Out,
        );

        z.key(0.0, b::stance(), Lin).key(
            1.10,
            b::stance().with(|p| {
                p.hy = -0.15;
                p.look = -8.0;
            }),
            InOut,
        );
        z.key(1.46, b::crack_wind(), InOut).drift(1.62, 0.06);
        z.key(1.71, b::crack_hit(), In).drift(1.86, 0.05);
        z.key(2.14, b::flex(), InOut).drift(2.42, 0.05);
        z.key(
            2.68,
            b::stance().with(|p| {
                p.look = 10.0;
            }),
            InOut,
        );

        // ---- 2. Both run for the light ---------------------------------------------------------------------------
        a.key(
            2.80,
            v::squat().with(|p| {
                p.hx = -0.10;
                p.ll.x = 0.36;
                p.rl.x = -0.36;
                p.wa = 176.0;
                p.lean = 30.0;
                p.look = 12.0;
            }),
            Out,
        );
        a.go(2.80, Go::Dash(9.6, 0.13));
        a.cycle(2.93, v::run, v::STRIDE, Out)
            .cycle(3.10, v::run, v::STRIDE, Lin);
        a.key(3.17, unlocked(v::squat()), Out);
        a.key(3.23, v::rise(), Snap);
        a.go(
            3.20,
            Go::Arc {
                v: vec3(7.6, 15.4, 0.0),
                g: 40.0,
                drag: 0.0,
            },
        );
        let l = a.lands(3.20, 0.0);
        a.key(
            3.42,
            v::rise().with(|p| {
                p.look = 14.0;
                p.lean = 16.0;
            }),
            Lin,
        );
        a.key(3.60, v::apex(), InOut)
            .key(l - 0.06, v::fall(), InOut);
        a.key(l + 0.035, v::land(), Out);
        let x = a.root(l).x;
        a.go(l, Go::To(x + 0.55, l + 0.32, Out));
        a.key(
            l + 0.13,
            unlocked(v::land()).with(|p| {
                p.hy = -0.46;
                p.sq = 0.0;
            }),
            Out,
        );
        a.key(l + 0.30, v::skid().with(|p| p.hy = -0.38), InOut);
        a.face(l + 0.33, -1.0, 0.10);
        let la = l;

        z.key(
            2.84,
            b::squat().with(|p| {
                p.hx = -0.12;
                p.lean = 26.0;
                p.look = 6.0;
                p.rl.x = -0.34;
                p.ll.x = 0.30;
            }),
            InOut,
        );
        z.key(
            2.95,
            b::squat().with(|p| {
                p.hx = 0.16;
                p.hy = -0.32;
                p.lean = 44.0;
                p.look = -4.0;
                p.rl.x = -0.34;
                p.ll.x = 0.30;
            }),
            In,
        );
        z.go(2.90, Go::Dash(-6.7, 0.24));
        z.cycle(3.16, b::run, b::STRIDE, Out)
            .cycle(3.72, b::run, b::STRIDE, Lin);
        let x = z.root(3.76).x;
        z.go(3.76, Go::To(x - 1.35, 4.22, Out));
        z.key(3.86, b::skid(), Out).key(
            4.10,
            b::skid().with(|p| {
                p.hy = -0.30;
                p.lean = -16.0;
            }),
            Out,
        );
        z.face(4.16, 1.0, 0.13);

        // ---- 3. Poke, poke, block; the haymaker misses; punished -------------------------------------------------
        a.key(
            4.36,
            v::stance().with(|p| {
                p.hy = -0.22;
                p.lean = 10.0;
            }),
            Out,
        )
        .drift(4.46, 0.04);
        a.key(
            4.52,
            v::squat().with(|p| {
                p.wa = 178.0;
                p.rl.x = -0.36;
                p.ll.x = 0.30;
            }),
            Out,
        );
        a.go(4.52, Go::Dash(-10.5, 0.10));
        a.cycle(4.64, v::run, v::STRIDE, Out)
            .cycle(4.80, v::run, v::STRIDE, Lin);
        let bx = z.root(4.5).x; // where Brunt stands now
        let mut u = 4.66;
        while a.root(u).x > bx + 4.77 {
            u += 0.002;
        }
        a.go(u, Go::To(bx + 4.42, u + 0.14, Out));
        a.key(4.97, v::poke_wind(), Out)
            .key(5.02, v::poke_wind().with(|p| p.hx = -0.30), Out)
            .key(5.042, v::poke_mid(), In);
        a.key(5.065, v::poke_hit(), Lin).drift(5.14, 0.03);
        a.key(5.20, v::poke_mid(), InOut)
            .key(5.27, v::poke_wind(), Out);
        a.go(5.24, Go::To(bx + 4.17, 5.36, InOut));
        a.key(5.33, v::poke_wind().with(|p| p.hx = -0.28), Out)
            .key(5.353, v::poke_mid(), In)
            .key(5.375, v::poke_hit().with(|p| p.wa = 8.0), Lin)
            .drift(5.46, 0.03);
        a.key(
            5.60,
            v::stance().with(|p| {
                p.hy = -0.24;
                p.wa = 40.0;
            }),
            InOut,
        );
        a.cut(5.03, 5.10, Cut::Thrust).cut(5.34, 5.41, Cut::Thrust);

        z.key(4.40, b::stance().with(|p| p.hy = -0.16), Out)
            .drift(4.68, 0.05);
        z.key(4.90, b::block(), Out).drift(5.06, 0.02);
        z.go(5.068, Go::To(bx - 0.28, 5.22, Out));
        z.key(5.10, b::block_hit(), Snap)
            .key(5.24, unlocked(b::block()), InOut)
            .key(5.37, unlocked(b::block()).with(|p| p.hy = -0.22), InOut);
        z.go(5.378, Go::To(bx - 0.55, 5.52, Out));
        z.key(5.41, b::block_hit(), Snap)
            .key(5.50, b::block().with(|p| p.hx = 0.0), Out);
        // answers with everything he has
        z.key(5.66, b::hook_wind(), Out).drift(5.84, 0.07);
        z.go(5.82, Go::To(bx + 1.85, 5.95, Out));
        z.key(5.905, b::hook_mid(), In)
            .key(5.95, b::hook_hit(), Lin)
            .key(6.06, b::hook_over(), Out)
            .drift(6.24, 0.05);
        z.cut(5.86, 6.02, Cut::Swing);
        // Vane is not there any more
        a.key(
            5.76,
            v::squat().with(|p| {
                p.wa = 74.0;
                p.hy = -0.30;
                p.lean = 8.0;
                p.rl.x = -0.36;
                p.ll.x = 0.30;
            }),
            Out,
        );
        a.key(5.85, v::hop_back(), Out);
        a.go(
            5.80,
            Go::Arc {
                v: vec3(7.4, 4.6, 0.0),
                g: 42.0,
                drag: 0.6,
            },
        );
        let l = a.lands(5.80, 0.0);
        let x = a.root(l).x;
        a.go(l, Go::To(x + 0.22, l + 0.09, Out));
        a.wound(360.0);
        a.key(
            l + 0.03,
            v::launch_wind().with(|p| {
                p.hx = -0.24;
                p.lean = 20.0;
            }),
            Out,
        );
        let fist = bx + 1.85;
        a.key(6.13, v::launch_wind(), Out);
        a.go(6.10, Go::To(fist + 2.5, 6.25, InOut));
        a.key(6.185, v::launch_low(), In)
            .key(6.222, v::launch_mid(), Lin)
            .key(6.262, v::launch_hit(), Lin)
            .key(6.36, v::launch_over(), Out);
        a.cut(6.15, 6.32, Cut::Swing);

        // ---- 4. Three in the air ---------------------------------------------------------------------------------
        z.go(
            6.245,
            Go::Arc {
                v: vec3(-1.3, 12.2, 0.0),
                g: 25.0,
                drag: 0.35,
            },
        );
        z.key(6.30, b::hurt_up(), Snap)
            .key(
                6.55,
                b::hurt_up().with(|p| {
                    p.tum = -30.0;
                    p.look = 40.0;
                }),
                Out,
            )
            .key(6.72, b::hurt_up().with(|p| p.tum = -44.0), InOut);
        a.key(
            6.44,
            v::squat().with(|p| {
                p.look = 46.0;
                p.rl.x = -0.14;
                p.ll.x = 0.34;
            }),
            InOut,
        );
        a.key(6.52, v::rise(), Snap);
        a.go(
            6.48,
            Go::Arc {
                v: vec3(-2.6, 15.6, 0.0),
                g: 40.0,
                drag: 0.0,
            },
        );
        a.wound(360.0);
        a.key(6.67, v::air1_wind(), InOut)
            .key(6.72, v::air1_wind().with(|p| p.twist = 50.0), Out);
        a.key(6.765, v::air1_hit(), Lin).key(
            6.86,
            v::air1_hit().with(|p| {
                p.twist = -56.0;
                p.wa = 34.0;
                p.r.a = 26.0;
            }),
            Out,
        );
        a.cut(6.71, 6.82, Cut::Swing);
        a.go(
            6.765,
            Go::Arc {
                v: vec3(-2.0, 5.2, 0.0),
                g: 24.0,
                drag: 0.0,
            },
        );
        z.go(
            6.765,
            Go::Arc {
                v: vec3(-2.0, 5.6, 0.0),
                g: 23.0,
                drag: 0.0,
            },
        );
        z.key(6.80, b::hurt_mid().with(|p| p.tum = -30.0), Snap)
            .key(
                7.02,
                b::hurt_mid().with(|p| {
                    p.tum = -58.0;
                    p.bend = 40.0;
                }),
                Out,
            )
            .key(
                7.12,
                b::hurt_mid().with(|p| {
                    p.tum = -66.0;
                    p.bend = 34.0;
                }),
                InOut,
            );
        // the wheel
        a.key(6.96, v::air2_wind().with(|p| p.tum = 40.0), InOut);
        a.key(7.13, v::air2_hit().with(|p| p.tum = 352.0), In);
        a.rolled(360.0);
        a.key(
            7.22,
            v::air2_hit().with(|p| {
                p.tum = 16.0;
                p.bend = 0.0;
                p.wa = 10.0;
                p.r.a = 10.0;
                p.l.a = 20.0;
            }),
            Out,
        );
        a.cut(6.97, 7.20, Cut::Swing);
        a.go(
            7.13,
            Go::Arc {
                v: vec3(-1.7, 6.0, 0.0),
                g: 24.0,
                drag: 0.0,
            },
        );
        z.go(
            7.13,
            Go::Arc {
                v: vec3(-1.7, 5.4, 0.0),
                g: 24.0,
                drag: 0.0,
            },
        );
        z.key(7.17, b::hurt_side().with(|p| p.tum = -20.0), Snap)
            .key(7.40, b::hurt_side().with(|p| p.tum = 24.0), Out)
            .key(7.54, b::hurt_side().with(|p| p.tum = 34.0), InOut);
        // hangs, and hammers down
        a.key(7.40, v::air3_wind(), InOut).drift(7.50, 0.05);
        a.key(7.525, v::air3_mid(), In)
            .key(7.56, v::air3_hit(), Lin)
            .key(
                7.68,
                v::air3_hit().with(|p| {
                    p.wa = -72.0;
                    p.r.a = -58.0;
                    p.bend = 48.0;
                }),
                Out,
            );
        a.cut(7.49, 7.62, Cut::Swing);
        a.go(
            7.55,
            Go::Arc {
                v: vec3(0.6, 5.0, 0.0),
                g: 30.0,
                drag: 0.0,
            },
        );
        let up = z.root(7.55);
        z.go(
            7.55,
            Go::Arc {
                v: vec3(-2.4, -25.0, 0.0),
                g: 20.0,
                drag: 0.0,
            },
        );
        z.key(7.58, b::hurt_mid().with(|p| p.tum = -40.0), Snap);
        let l = z.lands(7.55, 0.0);
        z.key(
            l,
            b::hurt_mid().with(|p| {
                p.tum = -96.0;
                p.hy = -0.1;
            }),
            Lin,
        );
        // tech: takes the ground on the shoulder, over backwards, up
        let x = z.root(l).x;
        z.go(
            l,
            Go::Arc {
                v: vec3(-2.8, 5.2, 0.0),
                g: 34.0,
                drag: 0.0,
            },
        );
        let l2 = z.lands(l, 0.0);
        z.key(l + 0.10, b::tuck().with(|p| p.tum = -200.0), Out)
            .key(
                l2 - 0.02,
                b::tuck().with(|p| {
                    p.tum = -335.0;
                    p.hy = 0.22;
                    p.r.a = -20.0;
                }),
                Lin,
            );
        z.rolled(-360.0);
        z.go(l2, Go::To(x - 2.0, l2 + 0.55, Out));
        z.key(l2 + 0.13, b::plough(), Out).drift(l2 + 0.42, 0.04);
        let (slam1, tech) = (l, l2);
        // Vane comes down and picks up what fell out
        let lv = a.lands(7.56, 0.0);
        a.key(7.95, v::apex().with(|p| p.look = -26.0), InOut)
            .key(lv - 0.05, v::fall(), InOut)
            .key(lv + 0.03, v::land(), Out);
        a.key(
            lv + 0.20,
            v::land().with(|p| {
                p.hy = -0.46;
                p.look = 20.0;
                p.sq = 0.0;
            }),
            InOut,
        );

        let x = a.root(lv).x;
        a.go(lv, Go::To(x - 0.1, lv + 0.1, Out));

        // ---- 5. Too sure of himself ------------------------------------------------------------------------------
        let t = lv + 0.24;
        let home = z.root(l2 + 0.6).x; // Brunt from here on
        a.key(
            t,
            v::squat().with(|p| {
                p.rl.x = -0.42;
                p.ll.x = 0.30;
            }),
            Out,
        );
        a.key(t + 0.05, v::rise(), Snap);
        let g = t + 0.62; // the grab
        // from here the way is worked out backwards, so that he flies into the hand
        let hand = vec3(home + 1.95, 1.05, 0.0);
        let from = a.root(t);
        let tf = g - t;
        let gg = 34.0;
        a.go(
            t,
            Go::Arc {
                v: vec3(
                    (hand.x - from.x) / tf,
                    (hand.y + 0.5 * gg * tf * tf) / tf,
                    0.0,
                ),
                g: gg,
                drag: 0.0,
            },
        );
        a.key(
            t + 0.26,
            v::apex().with(|p| {
                p.wa = 100.0;
                p.r.a = 100.0;
                p.look = -20.0;
            }),
            InOut,
        );
        a.key(t + 0.42, v::dive(), InOut).key(
            g,
            v::dive().with(|p| {
                p.lean = 52.0;
                p.wa = -44.0;
            }),
            Lin,
        );
        a.cut(g - 0.14, g + 0.02, Cut::Thrust);
        z.key(
            g - 0.42,
            b::stance().with(|p| {
                p.hy = -0.2;
                p.look = 24.0;
            }),
            InOut,
        );
        z.key(g - 0.16, b::grab_wind(), Out)
            .drift(g - 0.05, 0.05)
            .key(g, b::grab_hit(), Lin);
        a.go(g + 0.001, Go::Held);
        a.key(
            g + 0.06,
            v::caught().with(|p| {
                p.bend = 46.0;
                p.look = -40.0;
                p.tum = 26.0;
            }),
            Snap,
        );
        a.key(g + 0.28, v::draped(), InOut);
        // struggles
        a.key(
            g + 0.42,
            v::draped().with(|p| {
                p.rl.x = 0.30;
                p.rl.y = 0.34;
                p.ll.x = -0.10;
                p.ll.y = 0.02;
                p.l.a = 130.0;
                p.look = 30.0;
                p.bend = -30.0;
            }),
            InOut,
        );
        a.key(
            g + 0.54,
            v::draped().with(|p| {
                p.l.a = 190.0;
                p.ll.y = 0.36;
                p.ll.x = 0.34;
                p.tum = -86.0;
            }),
            InOut,
        );
        z.key(g + 0.26, b::hoist(), InOut).drift(g + 0.52, 0.06);
        // behind him first: he turns under the raised arm
        let s1 = g + 0.80;
        z.key(
            g + 0.62,
            b::hoist().with(|p| {
                p.r.a = 88.0;
                p.look = 10.0;
                p.hy = -0.02;
            }),
            InOut,
        );
        z.face(g + 0.64, -1.0, 0.09);
        z.key(g + 0.70, b::slam_wind().with(|p| p.r.a = 100.0), Out)
            .key(s1, b::slam_hit(), In)
            .drift(s1 + 0.10, 0.03);
        a.key(
            g + 0.70,
            v::draped().with(|p| {
                p.tum = -40.0;
                p.bend = -50.0;
            }),
            InOut,
        );
        a.key(
            s1,
            v::floored().with(|p| {
                p.tum = 88.0;
                p.bend = -30.0;
                p.look = 40.0;
                p.r.a = 118.0;
                p.l.a = 84.0;
                p.rl.x = -0.20;
                p.rl.y = 0.04;
                p.rl.heel = 70.0;
                p.ll.x = 0.0;
                p.ll.y = 0.10;
                p.ll.heel = 60.0;
            }),
            In,
        );
        // and over to the front, let go
        let s2 = s1 + 0.46;
        z.key(
            s1 + 0.26,
            b::hoist().with(|p| {
                p.r.a = 88.0;
                p.hy = 0.0;
                p.look = 10.0;
            }),
            InOut,
        );
        z.face(s1 + 0.28, 1.0, 0.09);
        z.key(s1 + 0.36, b::slam_wind().with(|p| p.r.a = 104.0), Out)
            .key(s2, b::slam_hit(), In)
            .key(s2 + 0.05, b::slam_hit().with(|p| p.r.grip = 0.1), Out);
        a.key(
            s1 + 0.12,
            v::floored().with(|p| {
                p.tum = 76.0;
                p.bend = -34.0;
                p.look = 40.0;
                p.rl.x = -0.2;
                p.rl.y = 0.04;
                p.ll.x = 0.0;
                p.ll.y = 0.1;
            }),
            Out,
        );
        a.key(
            s1 + 0.34,
            v::draped().with(|p| {
                p.tum = 58.0;
                p.bend = 24.0;
                p.look = -30.0;
                p.r.a = 8.0;
                p.l.a = -14.0;
                p.rl.x = 0.34;
                p.ll.x = 0.12;
            }),
            InOut,
        );
        a.key(s2, v::floored(), In);
        // bounces up into the next one
        let down = vec3(home + 2.4, -0.98, 0.0);
        a.from(
            s2 + 0.004,
            down,
            Go::Arc {
                v: vec3(0.9, 8.5, 0.0),
                g: 26.0,
                drag: 0.0,
            },
        );
        a.key(
            s2 + 0.10,
            v::flung().with(|p| {
                p.tum = -70.0;
                p.bend = -40.0;
            }),
            Out,
        )
        .key(s2 + 0.44, v::flung().with(|p| p.tum = -28.0), InOut);
        let h = s2 + 0.50;
        z.key(s2 + 0.22, b::hook_wind(), InOut)
            .drift(h - 0.09, 0.07);
        z.go(h - 0.09, Go::To(home + 0.72, h, Out));
        z.key(h - 0.04, b::hook_mid(), In)
            .key(h, b::hook_hit().with(|p| p.r.a = 12.0), Lin)
            .key(h + 0.12, b::hook_over(), Out)
            .drift(h + 0.36, 0.05);
        z.cut(h - 0.085, h + 0.06, Cut::Swing);
        a.go(
            h,
            Go::Arc {
                v: vec3(17.5, 6.0, 0.0),
                g: 22.0,
                drag: 1.35,
            },
        );
        a.key(h + 0.04, v::hurt().with(|p| p.tum = -10.0), Snap)
            .key(h + 0.22, v::flung().with(|p| p.tum = -60.0), InOut);
        // turns it into a somersault, digs in at the edge
        let l = a.lands(h, 0.0);
        a.key(h + 0.36, v::tuck().with(|p| p.tum = -190.0), InOut)
            .key(l - 0.04, v::tuck().with(|p| p.tum = -330.0), Lin);
        a.rolled(-360.0);
        a.key(l + 0.04, v::slide().with(|p| p.sq = -0.06), Out);
        let x = a.root(l).x;
        a.go(l, Go::To((x + 1.1).min(5.4), l + 0.45, Out));
        a.key(l + 0.26, v::slide().with(|p| p.hy = -0.50), Out)
            .key(l + 0.54, v::prop(), InOut)
            .drift(l + 0.76, 0.05);
        let edge = l;

        // ---- 6. Light rains; both fill up ------------------------------------------------------------------------
        let r = l + 0.44;
        z.key(h + 0.72, b::stance(), InOut);
        z.key(r + 0.62, b::gather(), InOut)
            .drift(r + 0.94, 0.08)
            .key(r + 1.08, b::roar(), Out)
            .drift(r + 1.48, 0.06);
        a.key(
            r + 0.42,
            v::stance().with(|p| {
                p.hy = -0.16;
                p.look = 12.0;
                p.wa = 84.0;
            }),
            InOut,
        );
        a.key(
            r + 0.56,
            Pose {
                wa: 40.0,
                ..v::twirl(true)
            },
            InOut,
        )
        .key(
            r + 0.74,
            Pose {
                wa: -200.0,
                ..v::twirl(true)
            },
            Thru,
        );
        a.wound(-360.0);
        a.key(
            r + 0.90,
            v::stance().with(|p| {
                p.hy = -0.24;
                p.wa = 24.0;
            }),
            Back(0.12),
        )
        .drift(r + 1.40, 0.05);
        a.cut(r + 0.52, r + 0.88, Cut::Swing);
        // ---- 7. The clash ----------------------------------------------------------------------------------------
        let c0 = r + 1.56;
        z.go(c0 - 0.06, Go::Dash(7.6, 0.16));
        a.go(c0 + 0.02, Go::Dash(-10.5, 0.10));
        // when are they close enough
        let mut c = c0 + 0.2;
        while a.root(c).x - z.root(c).x > 3.5 {
            c += 0.002;
        }
        z.key(
            c0,
            b::squat().with(|p| {
                p.hx = 0.10;
                p.lean = 40.0;
                p.rl.x = -0.44;
                p.ll.x = 0.42;
            }),
            InOut,
        );
        z.cycle(c0 + 0.12, b::run, b::STRIDE, Out);
        a.key(c0 + 0.02, v::ready(), Out);
        a.cycle(c0 + 0.14, v::run, v::STRIDE, Out);
        if c > c0 + 0.36 {
            z.cycle(c - 0.20, b::run, b::STRIDE, Lin);
            a.cycle(c - 0.20, v::run, v::STRIDE, Lin);
        }
        z.key(c - 0.13, b::clash_wind(), Out)
            .key(c - 0.055, b::clash_wind().with(|p| p.hx = 0.05), Lin)
            .key(c, b::clash_hit(), Lin);
        a.key(c - 0.12, v::clash_wind(), Out)
            .key(c - 0.045, v::clash_wind().with(|p| p.hx = 0.05), Lin)
            .key(c, v::clash_hit(), Lin);
        z.cut(c - 0.05, c + 0.02, Cut::Swing);
        a.cut(c - 0.045, c + 0.02, Cut::Swing);
        let (xa, xz) = (a.root(c).x, z.root(c).x);
        a.go(c, Go::To(xa + 0.02, c + 0.02, Lin));
        z.go(c, Go::To(xz - 0.02, c + 0.02, Lin));
        // blown apart
        let o = c + 0.024;
        a.drift(o, 0.05);
        z.drift(o, 0.05);
        a.go(o, Go::To((xa + 3.1).min(6.0), o + 0.62, Out));
        z.go(o, Go::To(xz - 1.9, o + 0.66, Out));
        a.key(
            o + 0.07,
            v::hurt().with(|p| {
                p.rl.y = 0.0;
                p.ll.y = 0.02;
                p.bend = 40.0;
                p.look = -30.0;
                p.wa = 100.0;
            }),
            Snap,
        );
        a.key(o + 0.26, v::brake(), InOut).drift(o + 0.60, 0.05);
        z.key(o + 0.08, b::block_hit(), Snap)
            .key(o + 0.30, b::plough(), InOut)
            .drift(o + 0.48, 0.04);
        let blown = o;

        // ---- 8. The last word ------------------------------------------------------------------------------------
        // more light than he can hold: everything stops and looks at him
        let change = (o + 0.86, o + 1.58);
        z.key(
            change.0 - 0.10,
            b::gather().with(|p| {
                p.hy = -0.32;
                p.bend = 54.0;
            }),
            InOut,
        )
        .drift(change.0, 0.05);
        z.key(change.0 + 0.08, b::burst(), Snap);
        z.key(
            change.1,
            b::burst().with(|p| {
                p.bend = -42.0;
                p.look = 66.0;
                p.r.a = 150.0;
                p.l.a = 28.0;
                p.sq = 0.09;
                p.tilt = 16.0;
            }),
            InOut,
        );
        a.key(
            change.0 + 0.02,
            v::stance().with(|p| {
                p.wa = 96.0;
                p.hy = -0.14;
                p.lean = 8.0;
            }),
            InOut,
        );
        a.key(change.0 + 0.16, v::shield(), Out)
            .drift(change.1 - 0.14, 0.10);
        let q = o + 1.52;
        a.key(q - 0.02, v::ready(), Out);
        a.go(q - 0.02, Go::Dash(-10.0, 0.10));
        a.cycle(q + 0.09, v::run, v::STRIDE, Out)
            .cycle(q + 0.22, v::run, v::STRIDE, Lin);
        let j = q + 0.30;
        a.key(j - 0.01, unlocked(v::squat()), Out)
            .key(j + 0.06, v::rise(), Snap);
        let base = z.root(o + 0.7).x;
        let step = base + 0.55;
        let tf = 0.62;
        let k = j + tf; // the hit
        let from = a.root(j);
        let mark = vec3(step + 2.05, 0.60, 0.0);
        a.go(
            j,
            Go::Arc {
                v: vec3(
                    (mark.x - from.x) / tf,
                    (mark.y + 0.5 * 40.0 * tf * tf) / tf,
                    0.0,
                ),
                g: 40.0,
                drag: 0.0,
            },
        );
        a.key(j + 0.30, v::air3_wind(), InOut).key(
            k - 0.20,
            v::air3_wind().with(|p| {
                p.bend = -46.0;
                p.wa = 206.0;
            }),
            Out,
        );
        a.key(
            k - 0.09,
            v::air3_wind().with(|p| {
                p.bend = -20.0;
                p.lean = -14.0;
                p.wa = 158.0;
                p.r.a = 112.0;
                p.look = -20.0;
            }),
            In,
        );
        a.key(
            k,
            v::air3_mid().with(|p| {
                p.wa = 84.0;
                p.r.a = 84.0;
            }),
            Lin,
        );
        z.key(q + 0.22, b::hook_wind().with(|p| p.r.a = -200.0), InOut)
            .key(q + 0.42, b::charge(), InOut);
        z.key(
            k - 0.10,
            b::charge().with(|p| {
                p.hx = -0.42;
                p.hy = -0.50;
                p.twist = 64.0;
                p.lean = 10.0;
            }),
            Lin,
        );
        z.go(k - 0.085, Go::To(step, k + 0.01, Out));
        z.key(k - 0.035, b::smash_mid(), In)
            .key(k, b::smash_hit(), Lin);
        z.cut(k - 0.08, k + 0.14, Cut::Swing);
        // Vane leaves the picture
        a.go(
            k + 0.004,
            Go::Arc {
                v: vec3(31.0, 16.5, -26.0),
                g: 12.0,
                drag: 0.42,
            },
        );
        a.key(k + 0.05, v::blown().with(|p| p.tum = -40.0), Snap);
        a.key(k + 1.0, v::blown().with(|p| p.tum = -1180.0), Lin);
        // Brunt follows his fist round, lands on it, gets up
        z.go(
            k + 0.012,
            Go::Arc {
                v: vec3(0.9, 8.4, 0.0),
                g: 30.0,
                drag: 0.0,
            },
        );
        let lz = z.lands(k + 0.012, 0.0);
        let x = z.root(lz).x;
        z.go(lz, Go::To(x + 0.12, lz + 0.1, Out));
        z.key(k + 0.14, b::smash_over(), Out);
        z.key(k + 0.54, b::fall().with(|p| p.r.a = 118.0), InOut)
            .key(lz - 0.02, b::fall().with(|p| p.r.a = 96.0), InOut);
        z.key(lz + 0.05, b::land(), Out).drift(lz + 0.72, 0.05);
        z.key(
            lz + 1.12,
            b::win().with(|p| {
                p.r.a = 40.0;
                p.bend = 14.0;
                p.look = 0.0;
                p.r.ext = 0.7;
            }),
            InOut,
        );
        z.key(lz + 1.40, b::win(), Back(0.10))
            .drift(lz + 1.78, 0.03);
        z.key(
            lz + 1.92,
            b::win().with(|p| {
                p.r.a = 92.0;
                p.hy = 0.0;
                p.bend = -8.0;
            }),
            InOut,
        );
        z.key(lz + 2.03, b::planted(), In).key(
            lz + 2.26,
            b::planted().with(|p| {
                p.hy = -0.16;
                p.sq = 0.0;
                p.alive = 2.6;
            }),
            Out,
        );
        z.key(
            lz + 3.6,
            b::planted().with(|p| {
                p.hy = -0.19;
                p.sq = 0.0;
                p.look = 6.0;
                p.lean = 30.0;
                p.alive = 2.8;
            }),
            InOut,
        );
        let end = lz + 3.0;

        a.finish(end + 0.2);
        z.finish(end + 0.2);

        // ---- the ledger: blows, light, sounds, camera ------------------------------------------------------------
        let mut w = Write {
            f: Self {
                tracks: [a, z],
                clock: Clock::default(),
                hits: vec![],
                motes: vec![],
                events: vec![],
                fills: [vec![], vec![]],
                start_fill: [0.05, 0.05],
                shots: vec![],
                charge: (q + 0.16, k),
                change,
                over: [
                    vec![],
                    vec![
                        (change.0, change.1, 0.12),
                        (change.1, k - 0.1, 0.18),
                        (k + 0.01, k + 0.35, -0.3),
                    ],
                ],
                ko: (k + 0.86, Vec3::ZERO),
                end,
            },
            slow: vec![],
        };
        w.hit(
            5.068,
            Kind::Block,
            VANE,
            vec3(0.75, 1.45, 0.3),
            vec3(-1.0, 0.1, 0.0),
            0.35,
            0.07,
        );
        w.hit(
            5.378,
            Kind::Block,
            VANE,
            vec3(0.75, 1.5, 0.3),
            vec3(-1.0, 0.1, 0.0),
            0.4,
            0.08,
        );
        w.hit(
            6.238,
            Kind::Launcher,
            VANE,
            vec3(0.35, 1.2, 0.2),
            vec3(-0.2, 1.0, 0.0),
            0.6,
            0.15,
        );
        w.hit(
            6.76,
            Kind::Hit,
            VANE,
            vec3(0.3, 0.9, 0.2),
            vec3(-1.0, 0.3, 0.0),
            0.42,
            0.08,
        );
        w.hit(
            7.125,
            Kind::Hit,
            VANE,
            vec3(0.3, 1.2, 0.2),
            vec3(-0.7, 0.7, 0.0),
            0.5,
            0.09,
        );
        w.strike(
            7.546,
            Kind::Hit,
            VANE,
            up + vec3(0.2, 1.4, 0.2),
            vec3(-0.15, -1.0, 0.0),
            0.78,
            0.18,
        );
        let p = w.f.tracks[1].root(slam1);
        w.strike(
            slam1,
            Kind::Slam,
            VANE,
            p + vec3(0.0, 0.05, 0.0),
            vec3(0.0, 1.0, 0.0),
            0.6,
            0.05,
        );
        w.f.events.push(Event::new(tech, "dodge", BRUNT, 0.5, p));
        w.hit(
            g,
            Kind::Grab,
            BRUNT,
            vec3(0.0, 1.2, 0.2),
            vec3(-1.0, 0.4, 0.0),
            0.5,
            0.13,
        );
        w.strike(
            s1,
            Kind::Slam,
            BRUNT,
            vec3(home - 2.35, 0.05, 0.0),
            vec3(0.0, -1.0, 0.0),
            0.7,
            0.10,
        );
        w.strike(
            s2,
            Kind::Slam,
            BRUNT,
            vec3(home + 2.35, 0.05, 0.0),
            vec3(0.1, 1.0, 0.0),
            0.85,
            0.16,
        );
        w.hit(
            h,
            Kind::Hit,
            BRUNT,
            vec3(-0.1, 1.2, 0.2),
            vec3(1.0, 0.25, 0.0),
            0.8,
            0.17,
        );
        let mid = vec3((xa + xz) * 0.5 + 0.05, 1.75, 0.2);
        w.strike(
            c + 0.004,
            Kind::Clash,
            BRUNT,
            mid,
            vec3(1.0, 0.0, 0.0),
            0.95,
            0.62,
        );
        w.hit(
            k + 0.001,
            Kind::Smash,
            BRUNT,
            vec3(-0.15, 1.2, 0.2),
            vec3(0.85, 0.5, -0.2),
            1.0,
            0.46,
        );

        // light: lying on the way of each
        let taken = |who: usize, x: f32, tr: &Track, t0: f32| {
            let mut t = t0;
            while (tr.root(t).x - x) * (tr.root(t0).x - x).signum() > 0.15 && t < t0 + 3.0 {
                t += 0.005;
            }
            Some((who, t))
        };
        for (i, (x, y)) in [(-3.2, 0.9), (-2.3, 1.1), (0.6, 3.9), (1.5, 4.2)]
            .into_iter()
            .enumerate()
        {
            let k = taken(VANE, x, &w.f.tracks[0], 2.8);
            w.mote(2.10 + 0.07 * i as f32, vec3(x, y, 0.0), k, 0.045);
        }
        for (i, (x, y)) in [(2.9, 0.8), (1.9, 1.0), (0.4, 0.8), (-0.6, 1.0)]
            .into_iter()
            .enumerate()
        {
            let k = taken(BRUNT, x, &w.f.tracks[1], 2.9);
            w.mote(2.16 + 0.07 * i as f32, vec3(x, y, 0.0), k, 0.045);
        }
        // from Brunt, by the combo; Vane sweeps most of it up
        let tr = |t: f32, off: Vec3, w: &Write| w.f.tracks[1].root(t) + off;
        let c1 = vec3(0.0, 1.1, 0.2);
        let p = tr(6.24, c1, &w);
        w.spill(
            6.25,
            BRUNT,
            p,
            vec3(0.3, 1.0, 0.0),
            0.05,
            &[Some((VANE, 6.62)), Some((VANE, 6.70)), None],
        );
        let p = tr(6.76, c1, &w);
        w.spill(
            6.77,
            BRUNT,
            p,
            vec3(-0.6, 0.6, 0.0),
            0.03,
            &[Some((VANE, 7.24)), None],
        );
        let p = tr(7.12, c1, &w);
        w.spill(
            7.13,
            BRUNT,
            p,
            vec3(-0.2, 1.0, 0.0),
            0.03,
            &[Some((VANE, 7.44)), None],
        );
        w.spill(
            7.56,
            BRUNT,
            up + c1,
            vec3(0.3, 0.2, 0.0),
            0.05,
            &[
                Some((VANE, 7.90)),
                Some((VANE, 8.0)),
                Some((VANE, lv + 0.10)),
                None,
            ],
        );
        // Brunt gets up in the middle of some
        for (i, x) in [0.5, 1.0, -0.3, 0.2].into_iter().enumerate() {
            let t = tech + 0.30 + 0.09 * i as f32;
            w.mote(
                tech - 0.25 + 0.05 * i as f32,
                vec3(home + x, 0.7 + 0.35 * i as f32, 0.0),
                Some((BRUNT, t)),
                0.05,
            );
        }
        // out of Vane, into Brunt
        w.spill(
            s1 + 0.004,
            VANE,
            vec3(home - 2.0, 0.4, 0.1),
            vec3(0.2, 1.0, 0.0),
            0.08,
            &[Some((BRUNT, s1 + 0.34)), Some((BRUNT, s1 + 0.42)), None],
        );
        w.spill(
            s2 + 0.004,
            VANE,
            vec3(home + 2.0, 0.4, 0.1),
            vec3(-0.2, 1.0, 0.0),
            0.08,
            &[
                Some((BRUNT, s2 + 0.30)),
                Some((BRUNT, s2 + 0.36)),
                Some((BRUNT, s2 + 0.42)),
                None,
            ],
        );
        let p = w.f.tracks[0].root(h) + vec3(0.0, 1.2, 0.1);
        w.spill(
            h + 0.004,
            VANE,
            p,
            vec3(-0.2, 0.8, 0.0),
            0.08,
            &[
                Some((BRUNT, h + 0.52)),
                Some((BRUNT, h + 0.60)),
                Some((BRUNT, h + 0.68)),
                None,
            ],
        );
        // rain for both
        let (xv, xb) = (w.f.tracks[0].root(r + 0.8).x, w.f.tracks[1].root(r + 0.8).x);
        for i in 0..6u32 {
            let s = i as f32;
            let y = 1.3 + 0.5 * (i % 3) as f32;
            w.mote(
                r - 0.35 + 0.06 * s,
                vec3(xv - 1.5 + 0.55 * s, y + 0.4, 0.2 - 0.1 * s),
                Some((VANE, r + 0.20 + 0.10 * s)),
                0.075,
            );
            w.mote(
                r - 0.30 + 0.06 * s,
                vec3(xb + 1.4 - 0.55 * s, y, 0.2 - 0.1 * s),
                Some((BRUNT, r + 0.60 + 0.09 * s)),
                0.03,
            );
        }
        // the clash throws light everywhere
        let all: Vec<_> = (0..9)
            .map(|i| match i {
                0..=4 => Some((BRUNT, blown + 0.30 + 0.07 * i as f32)),
                5 | 6 => Some((VANE, blown + 0.45 + 0.1 * (i - 5) as f32)),
                _ => None,
            })
            .collect();
        w.spill(c + 0.021, VANE, mid, vec3(0.0, 1.0, 0.0), 0.0, &all);
        let full = blown + 0.66;
        w.f.fills[BRUNT].push((full - 0.02, 1.0)); // topped up: `fill` is clamped to 1
        w.f.events
            .push(Event::new(full, "full", BRUNT, 1.0, vec3(base, 1.2, 0.0)));
        // everything out of Vane
        let p = w.f.tracks[0].root(k) + vec3(0.0, 1.2, 0.1);
        w.spill(k + 0.004, VANE, p, vec3(1.0, 0.6, 0.0), 0.70, &[None; 14]);
        let ko = w.f.ko.0;
        w.f.ko.1 = w.f.tracks[0].root(ko) + vec3(0.0, 1.0, 0.0);

        // sounds
        for (t, k, f, p) in [
            (0.66, "whoosh", VANE, 0.3),
            (0.9, "whoosh", VANE, 0.35),
            (1.14, "whoosh", VANE, 0.4),
            (1.4, "whoosh", VANE, 0.45),
            (1.62, "whoosh", VANE, 0.5),
            (0.5, "cloth", VANE, 0.3),
            (1.35, "creak", BRUNT, 0.4),
            (1.71, "clatter", BRUNT, 0.7),
            (2.05, "creak", BRUNT, 0.5),
            (2.82, "dash", VANE, 0.5),
            (2.95, "dash", BRUNT, 0.5),
            (3.2, "jump", VANE, 0.6),
            (3.24, "cloth", VANE, 0.5),
            (la, "land", VANE, 0.45),
            (la + 0.05, "skid", VANE, 0.5),
            (3.78, "skid", BRUNT, 0.6),
            (4.54, "dash", VANE, 0.6),
            (5.04, "whoosh", VANE, 0.4),
            (5.35, "whoosh", VANE, 0.45),
            (5.55, "creak", BRUNT, 0.6),
            (5.90, "whoosh", BRUNT, 0.8),
            (5.80, "dodge", VANE, 0.5),
            (6.19, "whoosh", VANE, 0.7),
            (6.25, "launch", BRUNT, 0.6),
            (6.48, "jump", VANE, 0.7),
            (6.73, "whoosh", VANE, 0.5),
            (7.02, "whoosh", VANE, 0.6),
            (7.52, "whoosh", VANE, 0.75),
            (7.56, "launch", BRUNT, 0.8),
            (tech, "land", BRUNT, 0.6),
            (tech + 0.05, "skid", BRUNT, 0.7),
            (tech + 0.1, "clatter", BRUNT, 0.5),
            (lv, "land", VANE, 0.4),
            (t, "jump", VANE, 0.6),
            (g - 0.18, "whoosh", VANE, 0.5),
            (g - 0.03, "whoosh", BRUNT, 0.6),
            (g + 0.2, "creak", BRUNT, 0.6),
            (g + 0.4, "cloth", VANE, 0.5),
            (s1 - 0.06, "whoosh", BRUNT, 0.7),
            (s2 - 0.06, "whoosh", BRUNT, 0.8),
            (h - 0.05, "whoosh", BRUNT, 0.85),
            (h + 0.01, "launch", VANE, 0.8),
            (edge, "land", VANE, 0.5),
            (edge + 0.05, "skid", VANE, 0.6),
            (r + 1.06, "fill", BRUNT, 0.8),
            (r + 0.62, "whoosh", VANE, 0.4),
            (r + 0.55, "fill", VANE, 0.6),
            (c0, "dash", BRUNT, 0.7),
            (c0 + 0.03, "dash", VANE, 0.7),
            (c - 0.04, "whoosh", BRUNT, 0.8),
            (c - 0.04, "whoosh", VANE, 0.7),
            (blown, "skid", VANE, 0.8),
            (blown + 0.02, "skid", BRUNT, 0.8),
            (q, "dash", VANE, 0.6),
            (j, "jump", VANE, 0.8),
            (k - 0.05, "whoosh", BRUNT, 1.0),
            (k + 0.005, "launch", VANE, 1.0),
            (lz, "land", BRUNT, 0.9),
            (lz + 0.04, "clatter", BRUNT, 0.7),
            (lz + 1.0, "creak", BRUNT, 0.6),
            (lz + 1.3, "win", BRUNT, 1.0),
            (lz + 2.03, "clatter", BRUNT, 0.8),
            (lz + 1.99, "whoosh", BRUNT, 0.6),
            (change.0 + 0.02, "fill", BRUNT, 1.0),
        ] {
            w.say(t, k, f, p);
        }
        let kp = w.f.ko.1;
        w.f.events.push(Event::new(ko, "ko", VANE, 1.0, kp));

        // slow motion before the last blow, and a little after it
        w.slow = vec![(k - 0.20, k - 0.105, 0.16), (k + 0.02, k + 0.07, 0.35)];
        let stops: Vec<_> = w.f.hits.iter().map(|h| (h.t, h.stop)).collect();
        w.f.clock = Clock::new(&stops, &w.slow);
        let span = |c: &Clock, a: f32, b: f32| c.real(b) - c.real(a);
        for (t0, t1, _) in &w.slow {
            let e = Event {
                dur: Some(span(&w.f.clock, *t0, *t1)),
                ..Event::new(*t0, "slowmo", BRUNT, 1.0, vec3(base, 1.0, 0.0))
            };
            w.f.events.push(e);
        }
        let e = Event {
            dur: Some(span(&w.f.clock, q + 0.16, k - 0.08)),
            ..Event::new(q + 0.16, "charge", BRUNT, 1.0, vec3(base, 1.0, 0.0))
        };
        w.f.events.push(e);

        let e = Event {
            dur: Some(change.1 - change.0),
            ..Event::new(change.0, "transform", BRUNT, 1.0, vec3(base, 1.0, 0.0))
        };
        w.f.events.push(e);

        // camera
        let shot =
            |t0: f32, t1: f32, blend: f32, on: Focus, height: f32, turn: f32, roll: f32| Shot {
                t0,
                t1,
                blend,
                on,
                height,
                turn,
                roll,
            };
        use Focus::{Both, Fighter, Place};
        w.f.shots = vec![
            shot(
                -1.0,
                1.34,
                0.26,
                Fighter(VANE, vec3(0.45, 0.25, 0.0)),
                3.7,
                7.0,
                0.0,
            ),
            shot(
                1.46,
                2.36,
                0.2,
                Fighter(BRUNT, vec3(-0.35, 0.3, 0.0)),
                3.5,
                -7.0,
                0.0,
            ),
            shot(
                g + 0.05,
                g + 0.60,
                0.3,
                Fighter(BRUNT, vec3(0.4, 0.9, 0.0)),
                4.6,
                5.0,
                2.0,
            ),
            shot(
                edge + 0.16,
                r + 0.76,
                0.3,
                Fighter(VANE, vec3(-0.4, 0.3, 0.0)),
                4.0,
                -6.0,
                0.0,
            ),
            shot(
                r + 0.90,
                r + 1.42,
                0.24,
                Fighter(BRUNT, vec3(0.4, 0.3, 0.0)),
                4.0,
                6.0,
                0.0,
            ),
            shot(
                c - 0.02,
                c + 0.022,
                0.16,
                Both(vec3(0.0, 0.35, 0.0)),
                3.9,
                -6.0,
                -4.0,
            ),
            shot(
                blown + 0.62,
                change.1 - 0.06,
                0.28,
                Fighter(BRUNT, vec3(0.5, 0.45, 0.0)),
                4.1,
                9.0,
                -2.0,
            ),
            shot(
                q + 0.30,
                k - 0.18,
                0.3,
                Both(vec3(0.2, 0.35, 0.0)),
                6.2,
                6.0,
                2.0,
            ),
            shot(
                k - 0.17,
                k + 0.018,
                0.3,
                Fighter(BRUNT, vec3(1.0, 1.15, 0.0)),
                5.3,
                8.0,
                5.0,
            ),
            shot(
                k + 0.05,
                k + 0.54,
                0.16,
                Fighter(VANE, vec3(-0.5, 0.0, 0.0)),
                7.0,
                4.0,
                3.0,
            ),
            shot(
                k + 0.70,
                ko + 0.30,
                0.30,
                Place(vec3(9.6, 5.6, 0.0)),
                16.4,
                -4.0,
                0.0,
            ),
            shot(
                ko + 0.42,
                end + 2.0,
                0.55,
                Fighter(BRUNT, vec3(0.25, 0.42, 0.0)),
                3.9,
                9.0,
                0.0,
            ),
            shot(
                lz + 3.2,
                end + 2.0,
                1.5,
                Fighter(BRUNT, vec3(0.15, 0.10, 0.0)),
                2.75,
                13.0,
                -1.5,
            ),
        ];
        w.f
    }
}
