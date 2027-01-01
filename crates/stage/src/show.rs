//! The whole demo worked out in advance, so that any moment can be asked for: bones, cloth, light, hits, camera.
use crate::body::{Rig, Shape, along};
use crate::camera::{Eye, Lens};
use crate::chain::{Air, Chains};
use crate::ease::{hash, lerp, smooth};
use crate::fight::{EDGE, Event, Fight, Hit, Kind, Mote, PLATFORMS};
use crate::mesh::Model;
use crate::pose::Pose;
use crate::track::Cut;
use glam::{Affine3A, Mat3A, Vec3, Vec3A, vec3, vec3a};

pub const RATE: f32 = 120.0;

/// All four, in this order everywhere: Vane, Brunt, Imago, Fray.
pub const NAMES: [&str; 4] = ["vane", "brunt", "imago", "fray"];

/// Models and their rigs.
pub struct Cast {
    pub models: Vec<Model>,
    pub rigs: Vec<Rig>,
}
impl Cast {
    /// `read` gives the bytes of `<name>.ggf`.
    pub fn load(read: impl Fn(&str) -> Vec<u8>) -> Result<Self, String> {
        let models = NAMES
            .iter()
            .map(|n| Model::parse(&read(n)))
            .collect::<Result<Vec<_>, _>>()?;
        let rigs = models.iter().map(Rig::new).collect();
        Ok(Self { models, rigs })
    }
    /// Skinned vertices and normals in the fighter's own space; draw them under `Body::world`.
    pub fn skin(&self, b: &Body, pos: &mut Vec<Vec3>, nrm: &mut Vec<Vec3>) {
        self.models[b.who].skin(&self.rigs[b.who].skin(&b.bones), pos, nrm);
    }
    /// Gives a body another build. Everything that hangs on it goes along; cloth keeps off the slab.
    /// Ribbons and hit places of a `Frame` stay those of the body as built.
    pub fn reshape(&self, b: &mut Body, shape: &Shape) {
        if *shape == Shape::default() {
            return;
        }
        let (m, rig) = (&self.models[b.who], &self.rigs[b.who]);
        let mut new = vec![];
        rig.solve(&b.pose, shape, &mut new);
        for c in &m.chains {
            let par = new[m.bone(&c.parent)];
            let mut p =
                par.transform_point3a(rig.rest_at(c.first) - rig.rest_at(m.bone(&c.parent)));
            let soft = c.lift > 0.0;
            for i in 0..c.count {
                let old = b.bones[c.first + i];
                let u = i as f32 / (c.count - 1) as f32;
                let k = if soft {
                    shape.cloth * lerp(1.0, shape.strips, smooth(0.3, 0.75, u))
                } else {
                    1.0
                };
                let j = i.min(c.count - 2) + c.first;
                let line = (rig.rest_at(j + 1) - rig.rest_at(j)).normalize_or(Vec3A::Y);
                new[c.first + i] = Affine3A {
                    matrix3: old.matrix3 * along(line, k, 1.0),
                    translation: p,
                };
                if i + 1 < c.count {
                    p += (b.bones[c.first + i + 1].translation - old.translation) * k;
                    let floor = 0.03 - b.root.y;
                    if (b.root.x + p.x * b.facing).abs() < EDGE && p.y < floor && p.y > floor - 1.5
                    {
                        p.y = floor;
                    }
                }
            }
        }
        b.bones = new;
    }
    /// Somebody standing in a pose, cloth settled: for line-ups and sheets.
    pub fn statue(&self, who: usize, pose: &Pose, root: Vec3, facing: f32, fill: f32) -> Body {
        let mut bones = vec![];
        let pose = &pose.sized(self.models[who].size);
        self.rigs[who].solve(pose, &Shape::default(), &mut bones);
        let w = world(root, facing);
        let fly = pose.rl.lock < 0.5 && pose.ll.lock < 0.5;
        let mut c = Chains::new(&self.models[who]);
        let air = Air {
            wind: vec3a(facing * if fly { -6.0 } else { -2.5 }, 0.3, 0.0),
            floor: if fly { -99.0 } else { root.y },
            wing: pose.wing,
        };
        for _ in 0..90 {
            c.step(&w, &bones, &air, 1.0 / RATE);
        }
        c.write(&w, &mut bones);
        Body {
            who,
            root,
            facing,
            world: w,
            bones,
            pose: *pose,
            vel: Vec3::ZERO,
            fill,
            gulp: 0.0,
            hurt: 0.0,
            charge: 0.0,
            change: 0.0,
            wight: None,
            held: 9.0,
            act: 0.0,
            aim: Vec3::ZERO,
            airborne: fly,
            gone: false,
        }
    }
}

/// A fighter at one moment. `bones` are in the fighter's own space (looks to +x); `world` brings that into the world
/// and mirrors it when `facing` is -1.
#[derive(Clone)]
pub struct Body {
    /// which of the four, see `NAMES`
    pub who: usize,
    pub root: Vec3,
    pub facing: f32,
    pub world: Affine3A,
    pub bones: Vec<Affine3A>,
    pub pose: Pose,
    /// of the origin, metres a second
    pub vel: Vec3,
    /// 0..1 and beyond: up to about 1.3 while more goes in than there is room for. Swells a little with each mote
    pub fill: f32,
    /// 1 just when a mote went in, dies away
    pub gulp: f32,
    /// 1 at the moment of being hit, dies away in about a third of a second
    pub hurt: f32,
    /// 0..1 while charging the smash
    pub charge: f32,
    /// the transformation: 0 before, rises to 1 during the held pose (`Fight::change`), 1 ever after
    pub change: f32,
    /// how far gone beyond overdraft, 0..1, if the game says so; `None`: the style works it out from the rest
    pub wight: Option<f32>,
    /// seconds since the wight was first whole
    pub held: f32,
    /// a wight's own attack, 0..1, and the place in the world it is meant for
    pub act: f32,
    pub aim: Vec3,
    pub airborne: bool,
    /// blown up at the border: not to be drawn any more (the driver hides it)
    pub gone: bool,
}

/// A blow, seen from now.
#[derive(Clone, Copy)]
pub struct HitNow {
    pub hit: Hit,
    /// seconds since contact as the watcher counts them (runs on during hit stop)
    pub age: f32,
    /// the same in action time (stands still during hit stop)
    pub action_age: f32,
    /// true while the world stands still for it
    pub frozen: bool,
}

#[derive(Clone, Copy)]
pub struct MoteNow {
    pub id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub size: f32,
    /// 0..1: being pulled into somebody
    pub pull: f32,
    /// whom it was knocked out of
    pub from: Option<usize>,
    pub age: f32,
}

/// The way a weapon has just been: `a` near the hand, `b` at the outer end.
#[derive(Clone)]
pub struct Ribbon {
    pub fighter: usize,
    pub thrust: bool,
    /// a, b, age in action seconds; the newest last
    pub points: Vec<(Vec3, Vec3, f32)>,
}

pub struct Frame {
    /// seconds of the finished video
    pub t: f32,
    pub action_t: f32,
    /// how fast the action runs: 1, less in slow motion, almost 0 in hit stop
    pub speed: f32,
    /// in the fight: 0 Vane, 1 Brunt; more in line-ups
    pub fighters: Vec<Body>,
    pub hits: Vec<HitNow>,
    pub motes: Vec<MoteNow>,
    /// what happened in the last 0.8 seconds and how long ago: for dust, sparks, flashes
    pub events: Vec<(Event, f32)>,
    pub ribbons: Vec<Ribbon>,
    /// the blast at the border where somebody has gone out: place, seconds since
    pub blast: Option<(Vec3, f32)>,
    /// where somebody has just been: the body as it was then, seconds since
    pub ghosts: Vec<(Body, f32)>,
    pub eye: Eye,
}

/// How a style wants its figures: `None` = every frame; `Some(12.0)` = new drawings twelve times a second.
/// `hold_root`: the place is held as well, not only the pose.
#[derive(Clone, Copy, Default, Debug)]
pub struct Sampling {
    pub pose_fps: Option<f32>,
    pub hold_root: bool,
}

pub(crate) struct Step {
    pub root: Vec3,
    pub facing: f32,
    pub pose: Pose,
    pub bones: Vec<Affine3A>,
    pub airborne: bool,
}

/// One weapon stroke at fine steps.
struct Stroke {
    fighter: usize,
    thrust: bool,
    points: Vec<(f32, Vec3, Vec3)>,
}

pub struct Show {
    pub fight: Fight,
    pub duration: f32,
    pub events: Vec<Event>,
    steps: [Vec<Step>; 2],
    strokes: Vec<Stroke>,
    lens: Lens,
}

/// Rises at the start of a span, falls after it.
fn bump(s: (f32, f32), t: f32) -> f32 {
    smooth(s.0, s.0 + 0.08, t) * (1.0 - smooth(s.1, s.1 + 0.25, t))
}
pub(crate) fn world(root: Vec3, facing: f32) -> Affine3A {
    Affine3A {
        matrix3: Mat3A::from_diagonal(vec3(facing, 1.0, 1.0)),
        translation: root.into(),
    }
}
pub(crate) fn blend(a: &Affine3A, b: &Affine3A, t: f32) -> Affine3A {
    Affine3A {
        matrix3: a.matrix3 * (1.0 - t) + b.matrix3 * t,
        translation: a.translation.lerp(b.translation, t),
    }
}

impl Show {
    pub fn new(cast: &Cast) -> Self {
        let (models, rigs) = (&cast.models, &cast.rigs);
        let fight = Fight::script();
        let duration = fight.clock.real(fight.end);
        let n = (duration * RATE).ceil() as usize + 2;
        let mut chains = [Chains::new(&models[0]), Chains::new(&models[1])];
        let mut steps: [Vec<Step>; 2] = [Vec::with_capacity(n), Vec::with_capacity(n)];
        let mut events = fight.events.clone();
        for e in &mut events {
            e.t = fight.clock.real(e.t);
        }
        let mut stood = [[true; 2]; 2];
        for i in 0..n {
            let real = i as f32 / RATE;
            let t = fight.clock.action(real);
            let run = (fight.clock.action(real + 1.0 / RATE) - t) * RATE;
            // the holder first: the held one hangs in his hand
            for f in [1, 0] {
                let now = fight.tracks[f].at(t);
                let mut root = now.root;
                let mut bones = vec![];
                rigs[f].solve(&now.pose, &Shape::default(), &mut bones);
                if now.held {
                    let s: &Step = &steps[1][i];
                    let h = &s.bones[rigs[1].fist()];
                    let grip = h.transform_point3a(vec3a(0.02, -0.12, 0.30) * models[1].size);
                    root = world(s.root, s.facing).transform_point3a(grip).into();
                    root -= vec3(0.0, rigs[f].hip() * 1.08, 0.0);
                    root.y = root.y.max(-rigs[f].hip() * 1.08 + 0.17);
                }
                // the one who is hit shivers while the world stands still
                for h in &fight.hits {
                    let r = fight.clock.real(h.t);
                    if (h.victim == f || h.kind == Kind::Clash) && real >= r && real < r + h.stop {
                        let k = 1.0 - 0.75 * (real - r) / h.stop;
                        let s = if (((real - r) * 30.0) as u32).is_multiple_of(2) {
                            1.0
                        } else {
                            -1.0
                        };
                        let d = if h.dir.y > 0.8 {
                            vec3(0.35, 0.4, 0.0)
                        } else {
                            vec3(1.0, 0.1, 0.0)
                        };
                        root += d * (s * k * (0.03 + 0.055 * h.power));
                    }
                }
                // the charge shakes him, more and more
                let (c0, c1) = fight.charge;
                if f == 1 && t > c0 && t < c1 {
                    root.x += 0.022 * (t - c0) / (c1 - c0) * (real * 160.0).sin();
                }
                let w = world(root, now.facing);
                let over = root.x.abs() < EDGE;
                let air = Air {
                    // still air at first; heat rises from the last blow on
                    wind: vec3a(
                        -0.5 + 0.5 * (real * 0.9).sin(),
                        0.0,
                        0.25 * (real * 1.3).sin(),
                    ) + vec3a(
                        -2.6 + 1.1 * (real * 2.3).sin(),
                        1.9 + 0.9 * (real * 3.1).sin(),
                        0.5,
                    ) * smooth(fight.ko.0, fight.ko.0 + 0.6, t)
                        + vec3a(
                            if f == 0 { 7.0 } else { 0.0 },
                            if f == 0 { 1.0 } else { 5.0 },
                            0.0,
                        ) * bump(fight.change, t),
                    floor: if over && root.y > -0.6 { 0.0 } else { -99.0 },
                    wing: now.pose.wing,
                };
                // cloth goes on a little in hit stop
                chains[f].step(&w, &bones, &air, (run.clamp(0.12, 1.0)) / RATE);
                chains[f].write(&w, &mut bones);
                let airborne = !(now.planted[0] || now.planted[1])
                    && now.pose.rl.y.min(now.pose.ll.y) > 0.03
                    || root.y > 0.1 && !on_platform(root);
                // steps make a sound
                for k in 0..2 {
                    if now.planted[k] && !stood[f][k] && !airborne {
                        let near = events.iter().any(|e| {
                            e.fighter == f
                                && (e.t - real).abs() < 0.09
                                && ["land", "step", "slam"].contains(&e.kind)
                        });
                        if !near {
                            let v = steps[f]
                                .last()
                                .map_or(0.0, |s| s.root.distance(root) * RATE);
                            let base = if f == 0 { 0.12 } else { 0.4 };
                            events.push(Event::new(
                                real,
                                "step",
                                f,
                                (base + v * 0.035).min(1.0),
                                root,
                            ));
                        }
                    }
                    stood[f][k] = now.planted[k];
                }
                steps[f].push(Step {
                    root,
                    facing: now.facing,
                    pose: now.pose,
                    bones,
                    airborne,
                });
            }
        }
        events.sort_by(|a, b| a.t.total_cmp(&b.t));
        let mut strokes = vec![];
        for f in 0..2 {
            for (t0, t1, c) in &fight.tracks[f].cuts {
                let mut points = vec![];
                let n = ((t1 - t0) * 480.0) as usize;
                for i in 0..=n {
                    let t = t0 + (t1 - t0) * i as f32 / n as f32;
                    let now = fight.tracks[f].at(t);
                    let mut b = vec![];
                    rigs[f].solve(&now.pose, &Shape::default(), &mut b);
                    let w = world(now.root, now.facing);
                    let (p, q) = edge(&models[f], &rigs[f], &b, *c);
                    points.push((
                        t,
                        w.transform_point3a(p).into(),
                        w.transform_point3a(q).into(),
                    ));
                }
                strokes.push(Stroke {
                    fighter: f,
                    thrust: *c == Cut::Thrust,
                    points,
                });
            }
        }
        let mid = |f: usize| -> Vec<Vec3> {
            let up = if f == 0 { 1.15 } else { 0.95 };
            steps[f]
                .iter()
                .map(|s| s.root + vec3(0.0, up, 0.0))
                .collect()
        };
        let lens = Lens::film(&fight, &[mid(0), mid(1)]);
        Self {
            fight,
            duration,
            events,
            steps,
            strokes,
            lens,
        }
    }

    pub fn fill(&self, f: usize, t: f32) -> (f32, f32) {
        let (mut v, mut gulp) = (self.fight.start_fill[f], 0.0f32);
        for (at, d) in &self.fight.fills[f] {
            let x = t - at;
            if x > 0.0 {
                // quick, a little too far, back
                let k = 1.0 - (-x * 13.0).exp() * (x * 17.0).cos();
                v += d * k;
                if *d > 0.0 {
                    gulp = gulp.max((-x * 6.0).exp());
                }
            }
        }
        let mut over = 0.0f32;
        for (a, b, d) in &self.fight.over[f] {
            over += d * smooth(*a, *b, t);
        }
        (v.clamp(0.0, 1.0) + over.max(0.0), gulp)
    }

    /// One fighter at a time of the video, `t` may lie between steps.
    pub fn body(&self, f: usize, t: f32, s: Sampling) -> Body {
        let held = s.pose_fps.map_or(t, |fps| ((t + 1e-4) * fps).floor() / fps);
        let get = |t: f32| {
            let x = (t * RATE).clamp(0.0, (self.steps[f].len() - 2) as f32);
            (x as usize, x.fract())
        };
        let (i, k) = get(held);
        let (a, b) = (&self.steps[f][i], &self.steps[f][i + 1]);
        let k = if a.facing == b.facing { k } else { 0.0 };
        let (j, m) = get(if s.hold_root { held } else { t });
        let root = self.steps[f][j].root.lerp(self.steps[f][j + 1].root, m);
        let now = self.fight.clock.action(t);
        let (fill, gulp) = self.fill(f, now);
        let hurt = self
            .fight
            .hits
            .iter()
            .filter(|h| h.victim == f && !h.blocked)
            .map(|h| t - self.fight.clock.real(h.t))
            .filter(|a| *a >= 0.0)
            .map(|a| (-a * 9.0).exp())
            .fold(0.0, f32::max);
        let (c0, c1) = self.fight.charge;
        let charge = if f == 1 && now >= c0 && now < c1 {
            smooth(0.0, 0.7, (now - c0) / (c1 - c0))
        } else {
            0.0
        };
        let change = if f == 1 {
            ((now - self.fight.change.0) / (self.fight.change.1 - self.fight.change.0))
                .clamp(0.0, 1.0)
        } else {
            0.0
        };
        let vel = (self.steps[f][j + 1].root - self.steps[f][j].root) * RATE;
        Body {
            who: f,
            root,
            facing: a.facing,
            world: world(root, a.facing),
            bones: a
                .bones
                .iter()
                .zip(&b.bones)
                .map(|(p, q)| blend(p, q, k))
                .collect(),
            pose: a.pose.mix(&b.pose, k),
            vel,
            fill,
            gulp,
            hurt,
            charge,
            change,
            wight: None,
            held: 9.0,
            act: 0.0,
            aim: Vec3::ZERO,
            airborne: a.airborne,
            gone: f == 0 && now > self.fight.ko.0 + 0.03,
        }
    }

    pub fn frame(&self, t: f32, s: Sampling) -> Frame {
        let c = &self.fight.clock;
        let now = c.action(t);
        let speed = (c.action(t + 0.004) - now) / 0.004;
        let hits = self
            .fight
            .hits
            .iter()
            .map(|h| {
                let r = c.real(h.t);
                HitNow {
                    hit: *h,
                    age: t - r,
                    action_age: now - h.t,
                    frozen: t >= r && t < r + h.stop,
                }
            })
            .filter(|h| h.age >= 0.0 && h.age < 1.6)
            .collect();
        let motes = self
            .fight
            .motes
            .iter()
            .filter_map(|m| self.mote(m, now))
            .collect();
        let ribbons = self
            .strokes
            .iter()
            .filter_map(|s| {
                let p: Vec<_> = s
                    .points
                    .iter()
                    .filter(|p| p.0 <= now && now - p.0 < 0.16)
                    .map(|p| (p.1, p.2, now - p.0))
                    .collect();
                (p.len() > 1).then_some(Ribbon {
                    fighter: s.fighter,
                    thrust: s.thrust,
                    points: p,
                })
            })
            .collect();
        Frame {
            t,
            action_t: now,
            speed,
            fighters: vec![self.body(0, t, s), self.body(1, t, s)],
            hits,
            motes,
            events: self
                .events
                .iter()
                .map(|e| (*e, t - e.t))
                .filter(|e| (0.0..0.8).contains(&e.1))
                .collect(),
            ribbons,
            blast: Some((self.fight.ko.1, t - c.real(self.fight.ko.0)))
                .filter(|b| b.1 >= 0.0 && b.1 < 2.0),
            ghosts: vec![],
            eye: self.lens.at(t),
        }
    }

    fn mote(&self, m: &Mote, t: f32) -> Option<MoteNow> {
        if t < m.born {
            return None;
        }
        let age = t - m.born;
        let free = |t: f32| m.free(t);
        let mut pos = free(t);
        let mut pull = 0.0;
        if let Some((f, at)) = m.taken {
            if t >= at {
                return None;
            }
            let x = 1.0 - (at - t) / 0.26;
            if x > 0.0 {
                pull = x;
                let r = self.fight.clock.real(at);
                let i = ((r * RATE) as usize).min(self.steps[f].len() - 1);
                let s = &self.steps[f][i];
                let chest = s.root + vec3(0.0, if f == 0 { 1.4 } else { 1.1 }, 0.1);
                let side = (hash(m.id * 7) - 0.5) * 1.6;
                let q = pos + vec3(side * 0.5, 0.5 + side.abs() * 0.4, 0.2) * (x * (1.0 - x) * 2.0);
                pos = q.lerp(chest, x * x * x);
            }
        } else if age > m.life {
            return None;
        }
        let v = (free(t + 0.01) - free(t)) * 100.0;
        let grow = smooth(0.0, 0.18, age) * (1.0 + 0.6 * (1.0 - smooth(0.1, 0.4, age)));
        let fade = if m.taken.is_none() {
            1.0 - smooth(m.life - 0.4, m.life, age)
        } else {
            1.0
        };
        Some(MoteNow {
            id: m.id,
            pos,
            vel: v,
            size: m.size * lerp(1.0, 0.45, pull * pull) * grow * fade,
            pull,
            from: m.from,
            age,
        })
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
            "weapons": ["pole", "fist"],
            "half_width": EDGE,
            "events": ev,
        }))
        .unwrap_or_default()
    }
}

pub fn on_platform(p: Vec3) -> bool {
    PLATFORMS
        .iter()
        .any(|(x, y, w)| (p.x - x).abs() < *w && (p.y - y).abs() < 0.05)
}

fn edge(m: &Model, r: &Rig, b: &[Affine3A], c: Cut) -> (Vec3A, Vec3A) {
    if m.name == "vane" {
        let w = &b[m.bone("weapon")];
        match c {
            Cut::Swing => (
                w.transform_point3a(vec3a(0.45, 0.0, 0.0)),
                w.transform_point3a(vec3a(1.36, 0.0, 0.0)),
            ),
            Cut::Thrust => (
                w.transform_point3a(vec3a(1.1, -0.26, 0.0)),
                w.transform_point3a(vec3a(1.1, 0.26, 0.0)),
            ),
        }
    } else {
        let h = b[r.fist()].translation;
        let e = b[m.bone("rfore")].translation;
        let d = (h - e).normalize_or(Vec3A::X);
        match c {
            Cut::Swing => (h - d * 0.1, h + d * 0.55),
            Cut::Thrust => (
                h + d * 0.4 - vec3a(-d.y, d.x, 0.0) * 0.22,
                h + d * 0.4 + vec3a(-d.y, d.x, 0.0) * 0.22,
            ),
        }
    }
}
