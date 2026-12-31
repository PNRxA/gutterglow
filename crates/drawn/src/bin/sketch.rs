//! Single drawings as pictures, without Godot: `sketch line out.png fill=0.5 h=600` or `sketch fight out.png t=16.8 h=720`.
use gutterglow_drawn::brush::{Canvas, mix, noise, rgb};
use gutterglow_drawn::figure::HAZE;
use gutterglow_drawn::film::{FPS, Film};
use gutterglow_stage::show::Cast;
use gutterglow_stage::{lineup, vec2};
use std::path::Path;

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let get = |k: &str, d: f32| {
        a.iter()
            .find_map(|s| s.strip_prefix(&format!("{k}=")))
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let h = get("h", 600.0);
    let cast = Cast::load(|n| {
        std::fs::read(format!("godot/assets/fighters/{n}.ggf")).unwrap_or_default()
    })?;
    let line = a[1] == "line";
    let w = if line { h * 8.0 / 3.0 } else { h * 16.0 / 9.0 };
    let mut film = Film::new(cast, !line, vec2(w, h), get("calm", 0.0) > 0.0);
    if a[1] == "sheet" {
        for f in 0..2 {
            let s = film.sheet(f);
            let mut n = [0; 4];
            let mut i = 0;
            while i < s.len() {
                let k = s[i..].iter().take_while(|e| e.first == s[i].first).count();
                n[k.min(3)] += 1;
                i += k;
            }
            println!(
                "{f}: {} pictures, drawings on ones {}, on twos {}, on threes {}",
                s.len(),
                n[1],
                n[2],
                n[3]
            );
        }
        return Ok(());
    }
    let shots = if line {
        let c = Cast::load(|n| {
            std::fs::read(format!("godot/assets/fighters/{n}.ggf")).unwrap_or_default()
        })?;
        vec![film.still(
            &lineup::lineup(&c, get("fill", 0.5)),
            get("seed", 1.0) as u32,
        )]
    } else {
        let (from, n) = (get("t", 16.8), get("n", 1.0) as usize);
        let t0 = std::time::Instant::now();
        let v = (0..n)
            .map(|i| film.shot(from + i as f32 * get("step", 1.0) / FPS))
            .collect();
        println!("{:?} a picture", t0.elapsed() / n as u32);
        v
    };
    let cols = (get("cols", 4.0) as usize).min(shots.len());
    let mut all = Canvas::new(w as usize * cols, h as usize * shots.len().div_ceil(cols));
    for (i, s) in shots.iter().enumerate() {
        let mut c = Canvas::new(w as usize, h as usize);
        for y in 0..c.h {
            for x in 0..c.w {
                let n = noise(x as f32 / 90.0, y as f32 / 30.0, 1) * 0.12;
                let k = mix(HAZE, rgb(0x3c3644), (y as f32 / h - 0.6).abs() * 0.9 + n);
                let k = mix(k, rgb(0x15101c), s.mood.dark * 0.8);
                c.px[y * c.w + x] = [k[0], k[1], k[2], 1.0];
            }
        }
        c.over(&s.back, 0, 0);
        for k in &s.cards {
            let p = s.view.px(k.corner[0]);
            c.over(&k.cel.sheet, p.x.round() as i32, p.y.round() as i32);
        }
        c.over(&s.front, 0, 0);
        all.over(&c, ((i % cols) * c.w) as i32, ((i / cols) * c.h) as i32);
    }
    all.save(Path::new(&a[2]))
}
