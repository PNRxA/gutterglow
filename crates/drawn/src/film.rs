//! The exposure sheet and the camera stand: which drawing shows when, how long it is held, and all sheets of a picture.
//! The film runs at 24 pictures a second. Poses are held on twos and threes, on ones where it is fast; a contact always
//! gets its own drawing.
use crate::brush::{Canvas, Rgb};
use crate::figure::{Cel, Look, View, draw, groups};
use crate::fx;
use gutterglow_stage::body::Shape;
use gutterglow_stage::camera::Eye;
use gutterglow_stage::ease::hash;
use gutterglow_stage::fight::Kind;
use gutterglow_stage::show::{Body, Cast, Frame, Sampling, Show};
use gutterglow_stage::{Vec2, Vec3, vec2, vec3};
use std::sync::Arc;

pub const FPS: f32 = 24.0;

/// One line of the exposure sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exposure {
    /// the moment of the fight that is drawn; not always the one at which it shows
    pub pose: f32,
    /// first picture that shows it
    pub first: u32,
    /// contact, by the one who strikes
    pub strike: f32,
    /// contact, by the one who is struck
    pub struck: f32,
    pub smear: bool,
    pub squash: f32,
}

/// A drawing where it hangs in the world.
#[derive(Clone)]
pub struct Card {
    pub cel: Arc<Cel>,
    pub who: usize,
    /// new for each drawing
    pub id: u32,
    /// top left, top right, bottom right, bottom left
    pub corner: [Vec3; 4],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Mood {
    /// plates go down, 0..1
    pub dark: f32,
    /// what colour the light has that falls on them, and how much
    pub tint: Rgb,
    pub light: f32,
    /// only drawings, no plates: an impact picture
    pub impact: bool,
}

pub struct Shot {
    pub back: Canvas,
    pub front: Canvas,
    /// from the back to the front
    pub cards: Vec<Card>,
    pub mood: Mood,
    pub view: View,
}

/// The drawing that is on the stand: its number, the sheet, where it hangs, how full the figure was.
type Kept = (u32, Arc<Cel>, [Vec3; 4], f32);

pub struct Film {
    show: Option<Show>,
    cast: Cast,
    groups: Vec<Vec<u8>>,
    sheets: [Vec<Exposure>; 2],
    size: Vec2,
    /// no impact pictures
    pub calm: bool,
    lit: [f32; 4],
    kept: Vec<Option<Kept>>,
}

fn joints(cast: &Cast, b: &Body) -> [Vec3; 5] {
    let m = &cast.models[b.who];
    ["head", "rhand", "lhand", "rfoot", "weapon2"].map(|n| {
        let i = m.bone(n);
        b.world.transform_point3(b.bones[i].translation.into())
    })
}

impl Film {
    pub fn new(cast: Cast, fight: bool, size: Vec2, calm: bool) -> Self {
        let show = fight.then(|| Show::new(&cast));
        let sheets = match &show {
            Some(s) => [sheet(&cast, s, 0), sheet(&cast, s, 1)],
            None => [vec![], vec![]],
        };
        Self {
            groups: cast.models.iter().map(groups).collect(),
            show,
            cast,
            sheets,
            size,
            calm,
            lit: [0.0; 4],
            kept: vec![None; 24],
        }
    }

    /// The camera of the picture that shows at `t`.
    pub fn eye(&self, t: f32) -> Eye {
        match &self.show {
            Some(s) => {
                s.frame((t * FPS + 0.01).floor() / FPS, Sampling::default())
                    .eye
            }
            None => panic!("only the fight has a camera of its own"),
        }
    }
    /// How much light somebody gives off now, 0..1.
    pub fn light(&self, who: usize) -> f32 {
        self.lit[who].min(1.3)
    }

    pub fn sheet(&self, f: usize) -> &[Exposure] {
        &self.sheets[f]
    }

    fn cel(&self, b: &Body, e: Option<&Exposure>, view: &View, look: Look) -> Option<Cel> {
        let mut b = b.clone();
        let (strike, wind) = (e.map_or(0.0, |e| e.strike), b.charge);
        // what an animator exaggerates: the fist that comes at you, the arm that gathers strength
        // and the arm that is only a streak
        let far = if e.is_some_and(|e| e.smear) {
            0.22
        } else {
            0.0
        };
        let big = 1.0 + 0.28 * strike + 0.30 * wind;
        let s = if b.who == 1 {
            Shape {
                hand: [big, 1.0 + 0.2 * strike],
                fore: [1.0 + 0.20 * strike + 0.10 * wind + far, 1.0],
                arm: [1.0 + 0.12 * strike + 0.5 * far, 1.0],
                head: 1.06,
                ..Shape::default()
            }
        } else {
            Shape {
                hand: [1.12 + 0.25 * strike; 2],
                fore: [1.0 + 0.12 * strike + far; 2],
                arm: [1.0 + 0.10 * strike; 2],
                head: 1.12,
                strips: 1.25,
                ..Shape::default()
            }
        };
        self.cast.reshape(&mut b, &s);
        let (mut p, mut n) = (vec![], vec![]);
        self.cast.skin(&b, &mut p, &mut n);
        let mid = b.root + vec3(0.0, 1.0, 0.0);
        let v = b.vel.truncate();
        let k = if e.is_some() {
            (v.length() / 16.0).min(1.0) * 0.13
        } else {
            0.0
        };
        let dir = v.normalize_or_zero();
        let sq = e.map_or(0.0, |e| e.squash);
        for q in &mut p {
            let mut w = b.world.transform_point3(*q);
            if k > 0.005 {
                let d = (w - mid).truncate();
                let along = dir * d.dot(dir);
                let across = d - along;
                let d = along * (1.0 + k) + across * (1.0 - 0.5 * k);
                w = (vec2(mid.x, mid.y) + d).extend(w.z);
            }
            if sq > 0.0 {
                w.y = b.root.y + (w.y - b.root.y) * (1.0 - 0.13 * sq);
                w.x = b.root.x + (w.x - b.root.x) * (1.0 + 0.09 * sq);
            }
            *q = w;
        }
        for q in &mut n {
            *q = b.world.transform_vector3(*q);
        }
        draw(
            &self.cast.models[b.who],
            b.who,
            &self.groups[b.who],
            &p,
            &n,
            view,
            &look,
        )
    }

    /// Everything of the picture at `t`; the same between two pictures of the film.
    pub fn shot(&mut self, t: f32) -> Shot {
        let tick = (t * FPS + 0.01).floor() as u32;
        let t = tick as f32 / FPS;
        let Some(show) = &self.show else {
            return self.empty();
        };
        let f = show.frame(t, Sampling::default());
        let view = View::new(f.eye, self.size);
        let mood = fx::mood(&f, self.calm);
        for b in &f.fighters {
            self.lit[b.who] = if b.gone { 0.0 } else { b.fill + 0.5 * b.gulp };
        }
        let mut jobs = vec![];
        for i in 0..2 {
            let e = self.sheets[i][(tick as usize).min(self.sheets[i].len() - 1)];
            let b = &f.fighters[i];
            if b.gone {
                self.kept[i] = None;
                continue;
            }
            let key = e.first * 2 + u32::from(mood.impact);
            // light that goes in or out wants a new drawing too
            let same = self.kept[i]
                .as_ref()
                .is_some_and(|k| k.0 == key && ((k.3 - b.fill).abs() < 0.045 || tick % 2 == 1));
            if !same {
                let mut d = show.body(i, e.pose, Sampling::default());
                d.fill = b.fill;
                d.charge = b.charge;
                d.root = b.root;
                d.world.translation = b.root.into();
                jobs.push((i, key, d, e));
            }
        }
        let flash =
            |i: usize, e: &Exposure| mood.impact && (e.struck > 0.0 || f.speed < 0.5 && i == 1);
        let this = &*self;
        let mut done = vec![];
        let (mut back, mut front) = (None, None);
        std::thread::scope(|s| {
            let cels: Vec<_> = jobs
                .iter()
                .map(|(i, key, d, e)| {
                    let look = Look {
                        fill: d.fill,
                        gulp: f.fighters[*i].gulp,
                        flash: flash(*i, e),
                        over: ((d.fill - 1.0) / 0.3).clamp(0.0, 1.0),
                        seed: e.first * 3 + (d.fill * 50.0) as u32 + *i as u32,
                        ghost: false,
                    };
                    let view = &view;
                    s.spawn(move || {
                        let mut c = this.cel(d, Some(e), view, look)?;
                        if e.smear {
                            // multiples: where the weapon was a moment ago
                            for k in 1..=2 {
                                let mut g =
                                    show.body(*i, e.pose - 0.016 * k as f32, Sampling::default());
                                g.charge = 0.0;
                                let look = Look {
                                    ghost: true,
                                    seed: look.seed + k,
                                    ..look
                                };
                                if let Some(o) = this.cel(&g, None, view, look) {
                                    c = under(c, &o);
                                }
                            }
                        }
                        Some((*i, *key, c))
                    })
                })
                .collect();
            let b = s.spawn(|| fx::back(&this.cast, &f, &view, tick, &mood));
            front = Some(fx::front(&this.cast, &f, &view, tick, &mood));
            back = b.join().ok();
            done.extend(cels.into_iter().filter_map(|c| c.join().ok().flatten()));
        });
        for (i, key, c) in done {
            // nailed to the plane in which the fighter stands
            let corner = hang(&view, &c, f.fighters[i].root).map(|p| p - f.fighters[i].root);
            self.kept[i] = Some((key, Arc::new(c), corner, f.fighters[i].fill));
        }
        let mut cards: Vec<Card> = (0..2)
            .filter_map(|i| {
                let (id, cel, corner, fill) = self.kept[i].clone()?;
                // it goes along while in the air or fast, and stands still on its feet
                Some(Card {
                    cel,
                    who: i,
                    id: id * 64 + (fill * 40.0) as u32,
                    corner: corner.map(|c| c + f.fighters[i].root),
                })
            })
            .collect();
        // who struck last is on top
        let top = f
            .hits
            .iter()
            .filter(|h| h.age < 1.6)
            .min_by(|a, b| a.age.total_cmp(&b.age))
            .map_or(0, |h| {
                if h.hit.kind == Kind::Block {
                    h.hit.victim
                } else {
                    h.hit.attacker
                }
            });
        if cards.len() == 2 && top == 0 {
            cards.reverse();
        }
        let (Some(back), Some(front)) = (back, front) else {
            panic!("a sheet is missing")
        };
        Shot {
            back,
            front,
            cards,
            mood,
            view,
        }
    }

    fn empty(&self) -> Shot {
        panic!(
            "no fight was asked for, {} figures at most",
            self.kept.len()
        )
    }

    /// Line-ups and sheets of poses: every figure once.
    pub fn still(&mut self, f: &Frame, seed: u32) -> Shot {
        let view = View::new(f.eye, self.size);
        let mut cards = vec![];
        for (i, b) in f.fighters.iter().enumerate() {
            self.lit[b.who] = b.fill;
            let look = Look {
                fill: b.fill,
                over: ((b.fill - 1.0) / 0.3).clamp(0.0, 1.0),
                seed: seed + i as u32,
                ..Look::default()
            };
            if let Some(c) = self.cel(b, None, &view, look) {
                cards.push(Card {
                    corner: hang(&view, &c, b.root),
                    cel: Arc::new(c),
                    who: b.who,
                    id: i as u32,
                });
            }
        }
        let mood = Mood::default();
        Shot {
            back: fx::back(&self.cast, f, &view, 0, &mood),
            front: Canvas::new(view.size.x as usize, view.size.y as usize),
            cards,
            mood,
            view,
        }
    }
}

fn hang(v: &View, c: &Cel, root: Vec3) -> [Vec3; 4] {
    let z = v.to(root).1;
    let s = vec2(c.sheet.w as f32, c.sheet.h as f32);
    [Vec2::ZERO, vec2(s.x, 0.0), s, vec2(0.0, s.y)].map(|d| v.back(c.at + d, z))
}

/// Puts `b` behind `a`; the sheet grows.
fn under(a: Cel, b: &Cel) -> Cel {
    let end = |c: &Cel| c.at + vec2(c.sheet.w as f32, c.sheet.h as f32);
    let lo = a.at.min(b.at);
    let hi = end(&a).max(end(b));
    let mut s = Canvas::new((hi.x - lo.x) as usize, (hi.y - lo.y) as usize);
    for c in [b, &a] {
        s.over(&c.sheet, (c.at.x - lo.x) as i32, (c.at.y - lo.y) as i32);
    }
    Cel {
        sheet: s,
        at: lo,
        metre: a.metre,
    }
}

/// Decides for every picture which drawing it shows.
fn sheet(cast: &Cast, show: &Show, f: usize) -> Vec<Exposure> {
    let n = (show.duration * FPS).ceil() as u32 + 1;
    let at = |t: f32| {
        joints(
            cast,
            &show.body(f, t.clamp(0.0, show.duration), Sampling::default()),
        )
    };
    // speed of the joints against the body's middle, metres a second
    let speed = |t: f32| {
        let (a, b) = (at(t - 0.01), at(t + 0.01));
        (0..5)
            .map(|i| a[i].distance(b[i]) / 0.02)
            .fold(0.0, f32::max)
    };
    let mut hits: Vec<(f32, f32, f32, f32)> = vec![];
    for h in &show.fight.hits {
        let me = h.attacker == f || h.kind == Kind::Clash;
        let hurt = h.victim == f || h.kind == Kind::Clash;
        if me || hurt {
            let on = |b: bool| if b { 0.4 + 0.6 * h.power } else { 0.0 };
            hits.push((show.fight.clock.real(h.t), h.stop, on(me), on(hurt)));
        }
    }
    let mut out: Vec<Exposure> = vec![];
    let mut i = 0;
    while i < n {
        let t = i as f32 / FPS;
        let hit = hits
            .iter()
            .find(|h| h.0 <= t + 0.001 && h.0 > t - 1.0 / FPS + 0.001);
        let land = show
            .events
            .iter()
            .filter(|e| e.fighter == f && matches!(e.kind, "land" | "slam"))
            .any(|e| e.t <= t && e.t > t - 1.5 / FPS);
        let v = speed(t);
        let mut hold = if v > 13.0 {
            1
        } else if v > 2.2 {
            2
        } else {
            3
        };
        let mut e = Exposure {
            pose: t,
            first: i,
            strike: 0.0,
            struck: 0.0,
            smear: false,
            squash: f32::from(land) * 0.8,
        };
        if let Some(h) = hit {
            e.pose = h.0 + 0.004;
            e.strike = h.2;
            e.struck = h.3;
            hold = ((h.1 * FPS) as u32).clamp(1, 3);
        } else {
            // not past the next contact
            for k in 1..hold {
                let u = (i + k) as f32 / FPS;
                if hits.iter().any(|h| h.0 <= u + 0.001 && h.0 > t + 0.001) {
                    hold = k;
                    break;
                }
            }
            if hold > 1 {
                // lean to the extreme: the slowest moment within reach, not the in-between
                let best = (0..=4)
                    .map(|k| t + (k as f32 / 4.0 - 0.15) * hold as f32 / FPS)
                    .min_by(|a, b| {
                        (speed(*a) + 0.4 * hash((a * 991.0) as u32)).total_cmp(&speed(*b))
                    });
                e.pose = best.unwrap_or(t).clamp(0.0, show.duration - 0.05);
                if let Some(h) = hits.iter().find(|h| h.0 > t && h.0 <= e.pose) {
                    e.pose = h.0 - 0.02;
                }
                if let Some(l) = out.last() {
                    e.pose = e.pose.max(l.pose);
                }
            }
            e.smear = v > 17.0;
        }
        for _ in 0..hold {
            out.push(e);
        }
        i += hold;
    }
    // still inside a hit stop: the contact stays, drawn again now and then
    for (i, e) in out.iter_mut().enumerate().skip(1) {
        let t = i as f32 / FPS;
        if let Some(h) = hits.iter().find(|h| t > h.0 && t < h.0 + h.1) {
            e.strike = h.2;
            e.struck = h.3;
            e.smear = false;
        }
    }
    out
}
