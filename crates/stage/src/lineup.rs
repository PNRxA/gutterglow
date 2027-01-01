//! Scenes that stand still: all four side by side, and a sheet of key poses.
use crate::camera::Eye;
use crate::pose::Pose;
use crate::show::{Body, Cast, Frame};
use crate::{brunt, others, vane};
use glam::{Vec3, vec3};

fn still(fighters: Vec<Body>, eye: Eye) -> Frame {
    Frame {
        t: 0.0,
        action_t: 0.0,
        speed: 1.0,
        fighters,
        hits: vec![],
        motes: vec![],
        events: vec![],
        ribbons: vec![],
        blast: None,
        ghosts: vec![],
        eye,
    }
}

/// The four on the slab. Made for a picture of 8 : 3.
pub fn lineup(cast: &Cast, fill: f32) -> Frame {
    let p = [
        (0, vane::stance(), -3.9, 1.0),
        (1, brunt::stance(), -1.05, 1.0),
        (2, others::imago::stance(), 1.75, -1.0),
        (3, others::fray::stance(), 4.1, -1.0),
    ];
    let f = p
        .iter()
        .map(|(w, p, x, d)| cast.statue(*w, p, vec3(*x, 0.0, 0.0), *d, fill))
        .collect();
    still(f, Eye::front(vec3(0.0, 1.2, 0.0), 3.9, 0.0))
}

/// Key poses in three rows of eight, floating; for a picture of 16 : 9.
pub fn poses(cast: &Cast, fill: f32) -> Frame {
    let all: Vec<(usize, Pose)> = vec![
        (0, vane::poise()),
        (0, vane::run(0.0, 1.0)),
        (0, vane::poke_hit()),
        (0, vane::launch_hit()),
        (0, vane::air1_hit()),
        (0, vane::air3_wind()),
        (0, vane::dive()),
        (0, vane::flung()),
        (1, brunt::stance()),
        (1, brunt::run(0.5, 1.0)),
        (1, brunt::block()),
        (1, brunt::hook_wind()),
        (1, brunt::hook_hit()),
        (1, brunt::hoist()),
        (1, brunt::smash_hit()),
        (1, brunt::roar()),
        (2, others::imago::stance()),
        (2, others::imago::flare()),
        (2, others::imago::slash()),
        (2, others::imago::leap()),
        (3, others::fray::stance()),
        (3, others::fray::coil()),
        (3, others::fray::lash()),
        (3, others::fray::leap()),
    ];
    let f = all
        .iter()
        .enumerate()
        .map(|(i, (w, p))| {
            let at = Vec3::new((i % 8) as f32 * 3.6 - 12.6, 4.6 - (i / 8) as f32 * 5.0, 0.0);
            cast.statue(*w, p, at, 1.0, fill)
        })
        .collect();
    still(f, Eye::front(vec3(0.3, 0.7, 0.0), 16.4, 0.0))
}
