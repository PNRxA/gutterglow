//! Paints the plates of the stage: `plates <folder> [name...]`, one png each.
use gutterglow_drawn::plates::{PLATES, paint};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    std::thread::scope(|s| {
        for p in PLATES
            .iter()
            .filter(|p| a.len() < 3 || a[2..].iter().any(|n| n == p.name))
        {
            let dir = &a[1];
            s.spawn(move || {
                let t = std::time::Instant::now();
                let c = paint(*p);
                let r = c.save(&Path::new(dir).join(format!("{}.png", p.name)));
                println!("{} {}x{} {:?} {r:?}", p.name, c.w, c.h, t.elapsed());
            });
        }
    });
}
