//! The wights of the four, one after the other: a short film of its own beside the fight. Who does what when is here; what
//! a wight looks like and how it moves is the style's (`Body::wight`, `act`, `aim`).
use crate::body::Shape;
use crate::camera::Eye;
use crate::chain::{Air, Chains};
use crate::ease::{Ease, hash, smooth};
use crate::fight::{Clock, EDGE, Event, Hit, Kind};
use crate::others::{fray, imago};
use crate::pose::{Arm, Pose, arm, on, up};
use crate::show::{Body, Cast, Frame, HitNow, NAMES, RATE, Step, blend, world};
use crate::track::{Go, Track};
use crate::{brunt, vane};
use glam::{Vec3, vec3, vec3a};

/// A value over time: between two keys it goes smoothly, or jumps if they are closer than a frame.
type Curve = Vec<(f32, f32)>;
fn value(c: &[(f32, f32)], t: f32) -> f32 {
    let Some(i) = c.iter().rposition(|k| k.0 <= t) else {
        return c.first().map_or(0.0, |k| k.1);
    };
    match c.get(i + 1) {
        Some(n) => c[i].1 + (n.1 - c[i].1) * smooth(c[i].0, n.0, t),
        None => c[i].1,
    }
}

struct Actor {
    who: usize,
    track: Track,
    fill: Curve,
    wight: Curve,
    act: Curve,
    /// whom the attack is for: actor and height above its feet
    prey: Option<(usize, f32)>,
    /// added to the place the track gives
    off: [Curve; 3],
    until: f32,
    /// goes without leaving anything
    swallowed: bool,
}
impl Actor {
    fn new(who: usize, x: f32, facing: f32, size: f32) -> Self {
        Self {
            who,
            track: Track::new(x, facing, size),
            fill: vec![(0.0, 1.0)],
            wight: vec![(0.0, 0.0)],
            act: vec![(0.0, 0.0)],
            prey: None,
            off: [vec![], vec![], vec![]],
            until: 99.0,
            swallowed: false,
        }
    }
    /// A black one to be used up.
    fn shadow(who: usize, x: f32, size: f32, until: f32) -> Self {
        Self {
            fill: vec![(0.0, 0.0)],
            until,
            ..Self::new(who, x, -1.0, size)
        }
    }
    fn add(&self, t: f32) -> Vec3 {
        vec3(
            value(&self.off[0], t),
            value(&self.off[1], t),
            value(&self.off[2], t),
        )
    }
}

/// One scene of the film. All times are action time.
struct Act {
    len: f32,
    actors: Vec<Actor>,
    stops: Vec<(f32, f32)>,
    slow: Vec<(f32, f32, f32)>,
    hits: Vec<Hit>,
    events: Vec<Event>,
    /// actor, when it is suddenly somewhere else
    gone: Vec<(usize, f32)>,
    /// time; middle of the picture, height of the picture, turn, roll
    cams: Vec<(f32, [f32; 5])>,
}

struct Ready {
    act: Act,
    clock: Clock,
    /// start and length in the video
    t0: f32,
    len: f32,
    steps: Vec<Vec<Step>>,
}

pub struct Reel {
    /// those who are not in the scene
    away: Vec<Body>,
    acts: Vec<Ready>,
    pub duration: f32,
    pub events: Vec<Event>,
}

fn say(ev: &mut Vec<Event>, t: f32, kind: &'static str, who: usize, power: f32, x: f32) {
    ev.push(Event::new(t, kind, who, power, vec3(x, 1.0, 0.0)));
}
#[allow(clippy::too_many_arguments)]
fn blow(
    t: f32,
    kind: Kind,
    a: usize,
    v: usize,
    pos: Vec3,
    dir: Vec3,
    power: f32,
    stop: f32,
) -> Hit {
    Hit {
        t,
        kind,
        attacker: a,
        victim: v,
        pos,
        dir,
        power,
        stop,
        blocked: false,
    }
}
const IN: Ease = Ease::In;
const OUT: Ease = Ease::Out;
const IO: Ease = Ease::InOut;
const SNAP: Ease = Ease::Snap;

/// Hung up by the chest: arms and legs follow.
fn hung(p: Pose) -> Pose {
    Pose {
        hy: 0.0,
        lean: -24.0,
        bend: 46.0,
        twist: 0.0,
        look: -52.0,
        r: Arm {
            grip: 0.3,
            ..arm(-74.0, 12.0, 0.95)
        },
        l: Arm {
            grip: 0.2,
            ..arm(-98.0, 14.0, 0.95)
        },
        rl: up(0.10, 0.10, 0.10, 62.0),
        ll: up(-0.10, 0.22, 0.09, 70.0),
        hold: 0.0,
        ..p
    }
}

/// Folded up small: what comes next comes out of this.
fn husk(p: Pose, k: f32) -> Pose {
    Pose {
        hy: -0.42 * k,
        lean: 38.0,
        bend: 54.0,
        twist: 0.0,
        look: -58.0,
        tilt: 0.0,
        r: Arm {
            sw: 30.0,
            ..arm(-40.0, -14.0, 0.52)
        },
        l: Arm {
            sw: 30.0,
            ..arm(-52.0, -14.0, 0.50)
        },
        rl: on(-0.20 * k, 0.10, 30.0, 14.0),
        ll: on(0.18 * k, 0.09, 12.0, 4.0),
        hold: 0.0,
        alive: 0.0,
        wing: 0.0,
        ..p
    }
}

/// How a wight comes: a first jolt, a wait, then all of it in two jerks.
fn comes(t: f32, k: f32) -> Curve {
    vec![
        (0.0, 0.0),
        (t, 0.0),
        (t + 0.05, 0.22),
        (t + 0.24 * k, 0.24),
        (t + 0.24 * k + 0.06, 0.60),
        (t + 0.46 * k, 0.63),
        (t + 0.46 * k + 0.09, 1.0),
    ]
}

fn gallows() -> Act {
    let mut a = Actor::new(0, -2.7, 1.0, 1.0);
    a.track
        .key(0.0, vane::poise(), IO)
        .key(0.9, vane::poise().with(|p| p.look = 2.0), IO)
        .key(1.35, vane::prop(), OUT)
        .drift(2.0, 0.05)
        .key(2.35, husk(vane::stance(), 1.0), IN)
        .key(2.75, husk(vane::stance(), 1.25), IO)
        .key(3.3, vane::poise(), SNAP)
        .key(8.0, vane::poise(), IO)
        .key(8.5, vane::prop(), OUT)
        .key(9.1, vane::stance(), IO);
    a.fill = vec![(0.0, 1.0), (1.2, 1.0), (2.0, 1.3), (7.6, 1.3), (8.4, 1.02)];
    a.wight = comes(2.8, 1.0);
    a.wight.extend([(7.85, 1.0), (8.2, 0.0)]);
    a.prey = Some((1, 1.28));
    a.act = vec![
        (0.0, 0.0),
        (5.55, 0.0),
        (6.30, 0.40),
        (6.34, 0.50),
        (7.15, 0.62),
        (7.40, 0.90),
        (7.7, 1.0),
        (7.84, 1.0),
        (7.85, 0.0),
    ];
    // it does not walk
    a.off[0] = vec![
        (0.0, 0.0),
        (4.75, 0.0),
        (4.755, -1.9),
        (5.30, -1.9),
        (5.305, 0.5),
    ];
    let mut f = Actor::shadow(3, 4.3, 1.0, 7.42);
    f.track
        .key(0.0, fray::stance(), IO)
        .key(3.2, fray::stance(), IO)
        .key(
            3.7,
            fray::coil().with(|p| {
                p.hy = -0.2;
                p.look = 14.0;
            }),
            OUT,
        )
        .drift(6.30, 0.04)
        .key(6.37, hung(fray::stance()), SNAP)
        .key(7.1, hung(fray::stance()).with(|p| p.look = -64.0), IO);
    f.off[1] = vec![(0.0, 0.0), (6.34, 0.0), (6.42, 0.34), (7.15, 1.05)];
    f.off[0] = vec![(0.0, 0.0), (6.33, 0.0), (6.39, 0.42), (7.15, 0.25)];
    let at = vec3(4.3, 1.28, 0.2);
    let mut e = vec![];
    for (t, k, p) in [
        (1.25, "cloth", 0.5),
        (2.0, "charge", 0.5),
        (2.8, "transform", 1.0),
        (3.5, "sway", 0.8),
        (4.75, "blink", 0.8),
        (5.30, "blink", 1.0),
        (5.6, "sway", 1.0),
        (6.32, "lance", 1.0),
        (7.42, "spill", 0.6),
        (7.85, "blink", 0.6),
        (8.05, "land", 0.3),
    ] {
        say(&mut e, t, k, 0, p, -2.7);
    }
    Act {
        len: 9.0,
        actors: vec![a, f],
        stops: vec![(6.335, 0.16)],
        slow: vec![(6.30, 6.33, 0.5)],
        hits: vec![blow(
            6.335,
            Kind::Hit,
            0,
            1,
            at,
            vec3(1.0, 0.25, 0.0),
            0.72,
            0.16,
        )],
        events: e,
        gone: vec![(0, 4.75), (0, 5.30), (0, 7.85)],
        cams: vec![
            (0.0, [-2.5, 1.15, 3.3, 6.0, 0.0]),
            (1.9, [-2.5, 1.20, 3.0, 2.0, 0.0]),
            (2.75, [-2.6, 0.95, 2.5, -2.0, -1.0]),
            (3.25, [-2.2, 2.30, 5.4, -4.0, 1.0]),
            (3.55, [-2.0, 3.05, 3.5, -6.0, 2.0]),
            (4.55, [-1.9, 3.25, 2.7, -3.0, 2.0]),
            (4.95, [-1.6, 2.10, 6.3, 0.0, 0.0]),
            (6.0, [0.6, 2.25, 6.6, 3.0, 0.0]),
            (6.27, [0.5, 2.25, 6.7, 3.0, -1.0]),
            (6.45, [1.6, 2.20, 6.2, 5.0, 1.5]),
            (7.3, [1.4, 2.30, 5.9, 6.0, 1.0]),
            (8.2, [-1.9, 1.45, 4.6, 2.0, 0.0]),
            (9.0, [-2.1, 1.25, 3.7, 0.0, 0.0]),
        ],
    }
}

fn moult() -> Act {
    let mut a = Actor::new(2, -1.3, 1.0, 1.0);
    a.track
        .key(0.0, imago::stance(), IO)
        .key(0.95, imago::stance().with(|p| p.tilt = -6.0), IO)
        .key(1.35, imago::flare(), OUT)
        .drift(1.95, 0.06)
        .key(2.30, husk(imago::stance(), 0.62), IN)
        .key(2.95, husk(imago::stance(), 0.78), IO)
        .key(3.6, hung(imago::stance()), OUT)
        .key(8.15, hung(imago::stance()), IO)
        .key(8.5, husk(imago::stance(), 0.5).with(|p| p.wing = 0.5), OUT)
        .key(9.0, imago::stance(), IO);
    a.fill = vec![(0.0, 1.0), (1.2, 1.0), (1.95, 1.3), (7.6, 1.3), (8.3, 1.02)];
    a.wight = comes(3.0, 1.35);
    a.wight.extend([(8.05, 1.0), (8.35, 0.0)]);
    a.prey = Some((1, 1.2));
    a.act = vec![
        (0.0, 0.0),
        (5.3, 0.0),
        (6.25, 0.30),
        (6.70, 0.42),
        (6.78, 0.50),
        (7.45, 0.70),
        (7.55, 0.80),
        (8.3, 1.0),
        (8.35, 1.0),
        (8.36, 0.0),
    ];
    a.track.go(5.35, Go::To(3.05, 6.45, IO));
    a.track.go(7.5, Go::To(1.9, 8.3, IO));
    let mut v = Actor::shadow(0, 3.5, 1.0, 6.80);
    v.swallowed = true;
    v.track
        .key(0.0, vane::stance(), IO)
        .key(3.4, vane::stance(), IO)
        .key(3.8, vane::ready(), OUT)
        .drift(5.6, 0.04)
        .key(6.1, vane::shield(), OUT)
        .drift(6.6, 0.05)
        .key(6.85, vane::hurt(), SNAP);
    let mut e = vec![];
    for (t, k, p, x) in [
        (1.2, "cloth", 0.6, -1.3),
        (2.0, "charge", 0.5, -1.3),
        (3.0, "transform", 1.0, -1.3),
        (3.32, "unfold", 1.0, -1.3),
        (4.5, "flutter", 0.6, -1.3),
        (5.4, "flutter", 1.0, 0.5),
        (6.77, "shut", 1.0, 3.2),
        (7.5, "flutter", 0.9, 3.0),
        (7.52, "spill", 0.8, 3.0),
        (7.5, "undone", 0.8, 3.1),
        (8.35, "land", 0.2, 1.9),
    ] {
        say(&mut e, t, k, 2, p, x);
    }
    Act {
        len: 9.1,
        actors: vec![a, v],
        stops: vec![(6.78, 0.10)],
        slow: vec![(6.60, 6.70, 0.4)],
        hits: vec![],
        events: e,
        gone: vec![],
        cams: vec![
            (0.0, [-1.2, 0.80, 2.5, 6.0, 0.0]),
            (1.3, [-1.2, 0.90, 2.5, 2.0, 0.0]),
            (2.0, [-1.2, 0.85, 2.3, -2.0, 0.0]),
            (2.95, [-1.25, 0.70, 1.9, -6.0, -2.0]),
            (3.5, [-1.2, 1.90, 5.0, -3.0, 1.0]),
            (3.9, [-1.1, 2.15, 5.4, 0.0, 0.0]),
            (4.35, [-0.5, 2.60, 3.4, 4.0, 1.0]),
            (5.15, [-0.3, 2.65, 3.1, 6.0, 1.0]),
            (5.7, [0.9, 2.15, 6.0, 2.0, 0.0]),
            (6.5, [2.6, 2.05, 5.4, -3.0, 0.0]),
            (6.8, [3.0, 1.95, 4.5, -3.0, -1.0]),
            (7.4, [3.0, 1.95, 4.1, -2.0, -1.0]),
            (7.75, [2.5, 2.15, 5.9, 0.0, 0.0]),
            (8.5, [1.9, 1.20, 3.8, 2.0, 0.0]),
            (9.1, [1.9, 0.90, 3.0, 2.0, 0.0]),
        ],
    }
}

fn spine() -> Act {
    let mut a = Actor::new(3, -3.2, 1.0, 1.0);
    a.track
        .key(0.0, fray::stance(), IO)
        .key(0.8, fray::stance().with(|p| p.look = 8.0), IO)
        .key(1.15, fray::coil(), OUT)
        .drift(1.9, 0.06)
        .key(2.15, husk(fray::stance(), 1.0), IN)
        .key(
            2.30,
            husk(fray::stance(), 0.8).with(|p| p.bend = 30.0),
            SNAP,
        )
        .key(2.55, husk(fray::stance(), 1.15), IN)
        .key(3.1, fray::stance(), OUT)
        .key(8.5, fray::stance(), IO)
        .key(8.9, fray::coil(), OUT)
        .key(9.4, fray::stance(), IO);
    a.fill = vec![(0.0, 1.0), (1.1, 1.0), (1.9, 1.3), (8.1, 1.3), (8.8, 1.02)];
    a.wight = comes(2.55, 1.1);
    a.wight.extend([(8.45, 1.0), (8.75, 0.0)]);
    a.prey = Some((1, 1.05));
    a.act = vec![
        (0.0, 0.0),
        (5.85, 0.0),
        (6.50, 0.30),
        (6.56, 0.40),
        (6.95, 0.52),
        (7.75, 0.80),
        (7.95, 0.90),
        (8.35, 1.0),
        (8.44, 1.0),
        (8.75, 0.0),
    ];
    // bursts
    a.track.go(4.55, Go::To(-1.5, 4.85, OUT));
    a.track.go(5.15, Go::To(-2.7, 5.35, OUT));
    a.track.go(5.55, Go::To(-1.1, 5.85, OUT));
    a.track.go(7.05, Go::To(-1.7, 7.6, IO));
    let mut b = Actor::shadow(1, 4.4, 1.17, 8.02);
    b.track
        .key(0.0, brunt::stance(), IO)
        .key(3.1, brunt::stance(), IO)
        .key(3.5, brunt::block(), OUT)
        .drift(6.5, 0.03)
        .key(6.62, brunt::hurt_mid(), SNAP)
        .drift(6.95, 0.05)
        .key(7.2, brunt::plough(), OUT)
        .drift(8.1, 0.03);
    b.track.go(7.0, Go::To(0.35, 7.75, IO));
    let mut e = vec![];
    for (t, k, p, x) in [
        (1.1, "creak", 0.4, -3.2),
        (1.9, "charge", 0.5, -3.2),
        (2.55, "transform", 1.0, -3.2),
        (2.85, "rattle", 1.0, -3.2),
        (4.55, "skitter", 1.0, -2.4),
        (5.15, "skitter", 0.8, -2.0),
        (5.55, "skitter", 1.0, -1.9),
        (5.95, "rattle", 0.6, -1.1),
        (6.52, "whip", 1.0, 2.0),
        (7.05, "skid", 1.0, 2.4),
        (7.85, "rattle", 0.9, 0.2),
        (8.0, "spill", 0.5, 0.2),
        (8.5, "cloth", 0.5, -1.7),
    ] {
        say(&mut e, t, k, 3, p, x);
    }
    Act {
        len: 9.3,
        actors: vec![a, b],
        stops: vec![(6.56, 0.13)],
        slow: vec![(6.50, 6.53, 0.5)],
        hits: vec![blow(
            6.56,
            Kind::Hit,
            0,
            1,
            vec3(4.1, 1.2, 0.3),
            vec3(-1.0, 0.3, 0.0),
            0.6,
            0.13,
        )],
        events: e,
        gone: vec![],
        cams: vec![
            (0.0, [-3.0, 0.95, 2.9, 6.0, 0.0]),
            (1.8, [-3.1, 0.90, 2.7, 2.0, 0.0]),
            (2.5, [-3.1, 0.70, 2.1, -3.0, 2.0]),
            (3.05, [-3.1, 1.55, 4.9, -2.0, -1.0]),
            (3.5, [-2.7, 1.10, 2.9, 4.0, -2.0]),
            (4.4, [-2.4, 1.05, 2.5, 7.0, -2.0]),
            (4.75, [-1.9, 1.75, 5.0, 3.0, 0.0]),
            (5.8, [-0.6, 1.95, 5.6, 2.0, 0.0]),
            (6.45, [0.7, 2.00, 6.3, 2.0, 0.0]),
            (6.65, [1.6, 1.90, 6.0, 4.0, 1.5]),
            (7.1, [1.4, 1.85, 5.9, 4.0, 1.0]),
            (7.9, [-0.5, 1.45, 4.3, 0.0, -1.0]),
            (8.5, [-1.2, 1.35, 4.3, 0.0, 0.0]),
            (9.3, [-1.6, 1.00, 3.1, 2.0, 0.0]),
        ],
    }
}

fn together() -> Act {
    let put = |who: usize, x: f32, z: f32, d: f32, k: f32, p: Pose, fill: f32| {
        let mut a = Actor::new(who, x, d, k);
        a.track.key(0.0, p, IO).key(9.0, p, IO);
        a.fill = vec![(0.0, fill)];
        a.wight = vec![(0.0, 1.0)];
        a.off[2] = vec![(0.0, z)];
        a
    };
    let mut a = vec![
        put(0, -4.1, -0.6, 1.0, 1.0, vane::poise(), 1.3),
        put(1, 4.1, -0.2, -1.0, 1.17, brunt::burst(), 1.3),
        put(2, 0.35, -1.2, 1.0, 1.0, hung(imago::stance()), 1.3),
        put(3, -0.7, 1.0, 1.0, 1.0, fray::stance(), 1.3),
    ];
    a[0].off[0] = vec![(0.0, 0.0), (1.9, 0.0), (1.905, -0.6)];
    a[2].off[1] = vec![(0.0, 0.62)];
    a[3].track.go(0.9, Go::To(0.1, 1.15, OUT));
    a[3].track.go(2.3, Go::To(-0.9, 2.6, OUT));
    let mut e = vec![];
    for (t, k, w, p, x) in [
        (0.05, "transform", 1, 0.8, 0.0),
        (0.3, "sway", 0, 0.7, -4.7),
        (0.5, "flutter", 2, 0.7, 0.0),
        (0.9, "skitter", 3, 0.9, 0.0),
        (1.9, "blink", 0, 0.7, -5.0),
        (2.3, "skitter", 3, 0.8, -0.4),
        (2.5, "rattle", 3, 0.6, -0.9),
    ] {
        say(&mut e, t, k, w, p, x);
    }
    Act {
        len: 3.6,
        actors: a,
        stops: vec![],
        slow: vec![],
        hits: vec![],
        events: e,
        gone: vec![(0, 1.9)],
        cams: vec![
            (0.0, [0.0, 2.55, 6.5, -4.0, 0.0]),
            (3.6, [-0.1, 2.50, 7.3, 4.0, 0.0]),
        ],
    }
}

impl Reel {
    pub fn new(cast: &Cast) -> Self {
        let mut t0 = 0.0;
        let mut acts = vec![];
        let mut events = vec![];
        for mut act in [gallows(), moult(), spine(), together()] {
            let clock = Clock::new(&act.stops, &act.slow);
            let len = clock.real(act.len);
            let n = (len * RATE) as usize + 3;
            let mut steps = vec![];
            for a in &mut act.actors {
                a.track.finish(act.len + 0.5);
                let (m, rig) = (&cast.models[a.who], &cast.rigs[a.who]);
                let mut c = Chains::new(m);
                let mut s: Vec<Step> = Vec::with_capacity(n);
                for i in 0..n {
                    let real = i as f32 / RATE;
                    let t = clock.action(real);
                    let run = (clock.action(real + 1.0 / RATE) - t) * RATE;
                    let now = a.track.at(t);
                    let root = now.root + a.add(t);
                    let mut bones = vec![];
                    rig.solve(&now.pose, &Shape::default(), &mut bones);
                    let w = world(root, now.facing);
                    let air = Air {
                        wind: vec3a(
                            -0.6 + 0.5 * (real * 0.9).sin(),
                            0.1,
                            0.2 * (real * 1.3).sin(),
                        ),
                        floor: if root.x.abs() < EDGE { 0.0 } else { -99.0 },
                        wing: now.pose.wing,
                    };
                    if s.last().is_some_and(|l| l.root.distance(root) > 0.4) {
                        c.reset();
                    }
                    c.step(&w, &bones, &air, run.clamp(0.12, 1.0) / RATE);
                    c.write(&w, &mut bones);
                    s.push(Step {
                        root,
                        facing: now.facing,
                        pose: now.pose,
                        bones,
                        airborne: root.y > 0.1,
                    });
                }
                steps.push(s);
            }
            for e in &act.events {
                events.push(Event {
                    t: t0 + clock.real(e.t),
                    ..*e
                });
            }
            for (k, a) in act.actors.iter().enumerate() {
                if a.until < act.len && !a.swallowed {
                    let s: &Vec<Step> = &steps[k];
                    let real = clock.real(a.until);
                    let at = s[((real * RATE) as usize).min(s.len() - 1)].root;
                    events.push(Event::new(
                        t0 + real,
                        "undone",
                        a.who,
                        0.8,
                        at + Vec3::Y * 1.1,
                    ));
                }
            }
            for (t, d) in &act.stops {
                events.push(Event {
                    dur: Some(*d),
                    ..Event::new(t0 + clock.real(*t), "hitstop", 0, 1.0, Vec3::ZERO)
                });
            }
            acts.push(Ready {
                act,
                clock,
                t0,
                len,
                steps,
            });
            t0 += len;
        }
        events.sort_by(|a, b| a.t.total_cmp(&b.t));
        let away = (0..NAMES.len())
            .map(|w| Body {
                gone: true,
                wight: Some(0.0),
                ..cast.statue(w, &vane::stance(), Vec3::ZERO, 1.0, 0.0)
            })
            .collect();
        Self {
            away,
            acts,
            duration: t0,
            events,
        }
    }

    /// When the scene with all four begins.
    pub fn last(&self) -> f32 {
        self.acts.last().map_or(0.0, |a| a.t0)
    }

    fn body(r: &Ready, k: usize, real: f32) -> Body {
        let a = &r.act.actors[k];
        let s = &r.steps[k];
        let x = (real * RATE).clamp(0.0, (s.len() - 2) as f32);
        let (i, mut f) = (x as usize, x.fract());
        let (p, q) = (&s[i], &s[i + 1]);
        if p.root.distance(q.root) > 0.4 {
            f = 0.0;
        }
        let t = r.clock.action(real);
        let root = p.root.lerp(q.root, f);
        let hurt = r
            .act
            .hits
            .iter()
            .filter(|h| h.victim == k)
            .map(|h| real - r.clock.real(h.t))
            .filter(|a| *a >= 0.0)
            .map(|a| (-a * 6.0).exp())
            .fold(0.0, f32::max);
        let aim = a
            .prey
            .map_or(root + vec3(3.0 * p.facing, 1.2, 0.0), |(v, h)| {
                let s = &r.steps[v];
                let j = i.min(s.len() - 1);
                s[j].root + vec3(0.0, h, 0.0)
            });
        let vel = (q.root - p.root) * RATE;
        Body {
            who: a.who,
            root,
            facing: p.facing,
            world: world(root, p.facing),
            bones: p
                .bones
                .iter()
                .zip(&q.bones)
                .map(|(x, y)| blend(x, y, f))
                .collect(),
            pose: p.pose.mix(&q.pose, f),
            vel: if vel.length() > 40.0 { Vec3::ZERO } else { vel },
            fill: value(&a.fill, t),
            gulp: 0.0,
            hurt,
            charge: 0.0,
            change: 0.0,
            wight: Some(value(&a.wight, t)),
            held: a
                .wight
                .iter()
                .find(|k| k.1 >= 1.0)
                .map_or(0.0, |k| if k.0 <= 0.0 { 9.0 } else { (t - k.0).max(0.0) }),
            act: value(&a.act, t),
            aim,
            airborne: p.airborne,
            gone: t > a.until,
        }
    }

    /// All four are in every frame, in the order of `NAMES`; those who are not in the scene are `gone`.
    pub fn frame(&self, t: f32) -> Frame {
        let r = self
            .acts
            .iter()
            .rev()
            .find(|a| a.t0 <= t)
            .unwrap_or(&self.acts[0]);
        let real = (t - r.t0).min(r.len - 0.001);
        let now = r.clock.action(real);
        let slot = |k: usize| r.act.actors[k].who;
        let fighters = (0..NAMES.len())
            .map(|who| match r.act.actors.iter().position(|a| a.who == who) {
                Some(k) => Self::body(r, k, real),
                None => self.away[who].clone(),
            })
            .collect::<Vec<_>>();
        let hits: Vec<HitNow> = r
            .act
            .hits
            .iter()
            .map(|h| {
                let at = r.clock.real(h.t);
                HitNow {
                    hit: Hit {
                        attacker: slot(h.attacker),
                        victim: slot(h.victim),
                        ..*h
                    },
                    age: real - at,
                    action_age: now - h.t,
                    frozen: real >= at && real < at + h.stop,
                }
            })
            .filter(|h| h.age >= 0.0 && h.age < 1.6)
            .collect();
        let ghosts = r
            .act
            .gone
            .iter()
            .filter_map(|(k, at)| {
                let at = r.clock.real(*at);
                let age = real - at;
                (0.0..1.7)
                    .contains(&age)
                    .then(|| (Self::body(r, *k, at - 0.012), age))
            })
            .collect();
        Frame {
            t,
            action_t: now,
            speed: (r.clock.action(real + 0.004) - now) / 0.004,
            fighters,
            motes: vec![],
            events: self
                .events
                .iter()
                .map(|e| (*e, t - e.t))
                .filter(|e| (0.0..1.6).contains(&e.1) && e.0.t >= r.t0)
                .collect(),
            ribbons: vec![],
            blast: None,
            ghosts,
            eye: Self::eye(r, real, &hits),
            hits,
        }
    }

    fn eye(r: &Ready, real: f32, hits: &[HitNow]) -> Eye {
        let t = r.clock.action(real);
        let c = &r.act.cams;
        // averaged over a little time, so that it has weight
        let mut w = [0.0f32; 5];
        let n = 9;
        for q in 0..n {
            let t = (t + (q as f32 / (n - 1) as f32 - 0.5) * 0.16).clamp(0.0, r.act.len);
            let i = c.iter().rposition(|k| k.0 <= t).unwrap_or(0);
            let b = c[(i + 1).min(c.len() - 1)];
            let k = if b.0 > c[i].0 {
                smooth(c[i].0, b.0, t)
            } else {
                0.0
            };
            for (j, w) in w.iter_mut().enumerate() {
                *w += (c[i].1[j] + (b.1[j] - c[i].1[j]) * k) / n as f32;
            }
        }
        let mut shake = 0.0f32;
        for h in hits {
            shake += 0.07 * h.hit.power * (-(h.age - h.hit.stop * 0.5).max(0.0) * 8.0).exp();
        }
        for e in &r.act.events {
            let a = t - e.t;
            if e.kind == "transform" && a > 0.0 {
                shake += 0.035 * e.power * (-a * 2.2).exp();
            }
            if e.kind == "shut" && a > 0.0 {
                shake += 0.06 * (-a * 8.0).exp();
            }
        }
        let ns = |s: f32| {
            let q = real * 12.0 + s * 17.0;
            let c = |k: f32| hash((k as i32 as u32).wrapping_add((s * 999.0) as u32)) * 2.0 - 1.0;
            let f = q.fract();
            c(q.floor()) + (c(q.floor() + 1.0) - c(q.floor())) * f * f * (3.0 - 2.0 * f)
        };
        let fov = 26.0f32;
        let d = w[2] * 0.5 / (fov.to_radians() * 0.5).tan();
        let at = vec3(w[0], w[1], 0.0) + vec3(ns(1.0), ns(2.0), 0.0) * shake;
        let a = w[3].to_radians();
        Eye {
            pos: at + vec3(a.sin() * d, d * 0.05, a.cos() * d),
            at,
            fov,
            roll: w[4] + ns(3.0) * shake * 6.0,
        }
    }

    pub fn events_json(&self) -> String {
        let r = |x: f32| (f64::from(x) * 1000.0).round() / 1000.0;
        let ev: Vec<serde_json::Value> = self
            .events
            .iter()
            .map(|e| {
                let mut j = serde_json::json!({"t": r(e.t), "kind": e.kind, "fighter": e.fighter, "power": r(e.power), "x": r(e.at.x), "y": r(e.at.y)});
                if let Some(d) = e.dur {
                    j["dur"] = r(d).into();
                }
                j
            })
            .collect();
        serde_json::to_string_pretty(&serde_json::json!({
            "duration": r(self.duration),
            "weapons": ["pole", "fist", "pole", "pole"],
            "half_width": EDGE,
            "events": ev,
        }))
        .unwrap_or_default()
    }
}
