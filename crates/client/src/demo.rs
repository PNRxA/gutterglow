//! The one node of the main scene: reads the command line, poses, lets the style draw, writes pictures.
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread::JoinHandle;

use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{
    ArrayMesh, Camera3D, FileAccess, INode3D, MeshInstance3D, Node3D, Os, RenderingServer,
};
use godot::obj::{EngineEnum, NewAlloc, NewGd};
use godot::prelude::*;
use gutterglow_stage::forms::Reel;
use gutterglow_stage::show::{Body, Cast, Frame, Sampling, Show};
use gutterglow_stage::{Affine3A, Vec3, lineup};

use crate::kit::{Fixed, custom_format, v3};
use crate::style::{Figure, Scene, Style, World, by_name};

struct Args {
    style: String,
    scene: Scene,
    fill: Option<f32>,
    from: f32,
    to: Option<f32>,
    times: Vec<f32>,
    fps: f32,
    out: Option<PathBuf>,
}

impl Args {
    fn read() -> Result<Self, String> {
        let mut a = Self {
            style: "plain".into(),
            scene: Scene::Fight,
            fill: None,
            from: 0.0,
            to: None,
            times: vec![],
            fps: 60.0,
            out: None,
        };
        for s in Os::singleton().get_cmdline_user_args().as_slice() {
            let s = s.to_string();
            let (k, v) = s.split_once('=').unwrap_or((&s, ""));
            let num = || {
                v.parse::<f32>()
                    .map_err(|_| format!("{s}: a number, please"))
            };
            match k {
                "--style" => a.style = v.into(),
                "--scene" => {
                    a.scene = match v {
                        "fight" => Scene::Fight,
                        "lineup" => Scene::Lineup,
                        "sheet" => Scene::Sheet,
                        "forms" => Scene::Forms,
                        _ => return Err(format!("no scene {v}")),
                    }
                }
                "--fill" => a.fill = Some(num()?),
                "--from" => a.from = num()?,
                "--to" => a.to = Some(num()?),
                "--fps" => a.fps = num()?,
                "--times" => {
                    a.times = v
                        .split(',')
                        .map(|t| t.parse().map_err(|_| format!("{s}: numbers, please")))
                        .collect::<Result<_, _>>()?;
                }
                "--out" => a.out = Some(v.into()),
                _ => return Err(format!("what is {k}")),
            }
        }
        Ok(a)
    }
}

type Picture = (PathBuf, u32, u32, Vec<u8>);

/// Everything that exists once the program runs.
struct Run {
    args: Args,
    cast: Cast,
    show: Option<Show>,
    reel: Option<Reel>,
    style: Box<dyn Style>,
    root: Gd<Node3D>,
    camera: Gd<Camera3D>,
    figures: Vec<Figure>,
    fixed: Vec<Fixed>,
    times: Vec<f32>,
    /// pictures asked for so far, counting those drawn twice at the start
    n: usize,
    send: Option<SyncSender<Picture>>,
    writer: Option<JoinHandle<()>>,
}

#[derive(GodotClass)]
#[class(base = Node3D, init)]
struct GutterglowDemo {
    run: Option<Run>,
    clock: f32,
    base: Base<Node3D>,
}

/// The first picture is drawn this often before it counts; shaders settle.
const WARM: usize = 3;

fn write(p: &Picture) -> Result<(), String> {
    let f = std::fs::File::create(&p.0).map_err(|e| e.to_string())?;
    let mut e = png::Encoder::new(BufWriter::new(f), p.1, p.2);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    e.set_compression(png::Compression::Fast);
    let mut w = e.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(&p.3).map_err(|e| e.to_string())
}

#[godot_api]
impl INode3D for GutterglowDemo {
    fn ready(&mut self) {
        let rs = RenderingServer::singleton();
        let (method, driver) = (
            rs.get_current_rendering_method().to_string(),
            rs.get_current_rendering_driver_name().to_string(),
        );
        godot_print!(
            "renderer: {method} {driver} {}",
            rs.get_video_adapter_name()
        );
        if method != "forward_plus" || driver != "vulkan" {
            godot_error!("Gutterglow needs Forward+ on Vulkan, this is {method} on {driver}");
            self.base().get_tree().quit_ex().exit_code(4).done();
            return;
        }
        match self.start() {
            Ok(r) => self.run = Some(r),
            Err(e) => {
                godot_error!("{e}");
                self.base().get_tree().quit_ex().exit_code(2).done();
            }
        }
    }

    fn process(&mut self, dt: f64) {
        let Some(mut r) = self.run.take() else { return };
        if r.args.out.is_some() {
            if r.n > WARM - 1 {
                self.keep(&r, r.n - WARM);
            }
            let next = (r.n + 1).saturating_sub(WARM);
            if next >= r.times.len() {
                drop(r.send.take());
                let ok = r.writer.take().is_none_or(|w| w.join().is_ok());
                self.base()
                    .get_tree()
                    .quit_ex()
                    .exit_code(if ok { 0 } else { 5 })
                    .done();
                return;
            }
            r.draw(r.times[next]);
            r.n += 1;
        } else {
            // live: round and round
            let end = r
                .show
                .as_ref()
                .map(|s| s.duration)
                .or(r.reel.as_ref().map(|s| s.duration))
                .unwrap_or(1.0);
            self.clock = (self.clock + dt as f32) % end;
            r.draw(self.clock);
        }
        self.run = Some(r);
    }
}

impl GutterglowDemo {
    fn start(&mut self) -> Result<Run, String> {
        let args = Args::read()?;
        let mut style = by_name(&args.style).ok_or_else(|| format!("no style {}", args.style))?;
        let cast = Cast::load(|n| {
            FileAccess::get_file_as_bytes(&format!("res://assets/fighters/{n}.ggf")).to_vec()
        })?;
        let show = (args.scene == Scene::Fight).then(|| Show::new(&cast));
        let reel = (args.scene == Scene::Forms).then(|| Reel::new(&cast));
        let length = show
            .as_ref()
            .map(|s| s.duration)
            .or(reel.as_ref().map(|s| s.duration));
        let times = if length.is_none() {
            vec![0.0]
        } else if args.times.is_empty() {
            let to = args.to.or(length).unwrap_or(0.0);
            (0..((to - args.from) * args.fps).round() as usize)
                .map(|i| args.from + i as f32 / args.fps)
                .collect()
        } else {
            args.times.clone()
        };
        let mut root = Node3D::new_alloc();
        self.base_mut().add_child(&root);
        let mut camera = Camera3D::new_alloc();
        camera.set_near(0.1);
        camera.set_far(400.0);
        root.add_child(&camera);
        camera.make_current();
        let fixed = cast
            .models
            .iter()
            .map(|m| Fixed {
                // Godot's front faces run the other way round
                index: m
                    .tris
                    .iter()
                    .flat_map(|t| [t[0] as i32, t[2] as i32, t[1] as i32])
                    .collect(),
                uv: m.uv.iter().map(|u| Vector2::new(u[0], u[1])).collect(),
                c0: m.a0.iter().flatten().copied().collect(),
                c1: m.a1.iter().flatten().copied().collect(),
                c2: m.pos.iter().flat_map(|p| [p[0], p[1], p[2], 0.0]).collect(),
            })
            .collect();
        let (mut send, mut writer) = (None, None);
        if let Some(o) = &args.out {
            std::fs::create_dir_all(o).map_err(|e| format!("{}: {e}", o.display()))?;
            if let Some(s) = &show {
                std::fs::write(o.join("events.json"), s.events_json())
                    .map_err(|e| e.to_string())?;
            }
            if let Some(s) = &reel {
                std::fs::write(o.join("events.json"), s.events_json())
                    .map_err(|e| e.to_string())?;
            }
            let (tx, rx) = sync_channel::<Picture>(4);
            send = Some(tx);
            writer = Some(std::thread::spawn(move || {
                for p in rx {
                    if let Err(e) = write(&p) {
                        panic!("{}: {e}", p.0.display());
                    }
                }
            }));
        }
        let first = scene(
            &args,
            &cast,
            show.as_ref(),
            reel.as_ref(),
            times[0],
            style.sampling(),
        )
        .0;
        let mut figures = vec![];
        for b in &first.fighters {
            let material = style.material(b.who, &cast);
            let mut node = MeshInstance3D::new_alloc();
            node.set_mesh(&ArrayMesh::new_gd());
            node.set_material_override(&material);
            root.add_child(&node);
            figures.push(Figure {
                who: b.who,
                node,
                material,
                pos: vec![],
                nrm: vec![],
                vel: vec![],
            });
        }
        let mut r = Run {
            args,
            cast,
            show,
            reel,
            style,
            root,
            camera,
            figures,
            fixed,
            times,
            n: 0,
            send,
            writer,
        };
        let (style, mut w) = r.split();
        style.setup(&mut w);
        Ok(r)
    }

    /// Takes the picture that was drawn since the last call.
    fn keep(&mut self, r: &Run, i: usize) {
        let vp = self.base().get_viewport();
        let img = vp.and_then(|v| v.get_texture()).and_then(|t| t.get_image());
        let Some(mut img) = img else {
            panic!("no picture")
        };
        img.convert(Format::RGB8);
        let Some(out) = &r.args.out else { return };
        let p = (
            out.join(format!("f{i:06}.png")),
            img.get_width() as u32,
            img.get_height() as u32,
            img.get_data().to_vec(),
        );
        if let Some(s) = &r.send
            && s.send(p).is_err()
        {
            panic!("the writer has stopped");
        }
    }
}

/// The moment to draw, and the bodies a sixtieth of a second earlier.
fn scene(
    a: &Args,
    cast: &Cast,
    show: Option<&Show>,
    reel: Option<&Reel>,
    t: f32,
    s: Sampling,
) -> (Frame, Vec<Body>) {
    if let Some(r) = reel {
        return (r.frame(t), vec![]);
    }
    match (a.scene, show) {
        (Scene::Fight, Some(show)) => {
            let mut f = show.frame(t, s);
            if let Some(v) = a.fill {
                f.fighters.iter_mut().for_each(|b| b.fill = v);
            }
            let old = (0..2)
                .map(|k| show.body(k, (t - 1.0 / 60.0).max(0.0), Sampling::default()))
                .collect();
            (f, old)
        }
        (Scene::Sheet, _) => (lineup::poses(cast, a.fill.unwrap_or(0.4)), vec![]),
        _ => (lineup::lineup(cast, a.fill.unwrap_or(1.0)), vec![]),
    }
}

impl Run {
    fn split(&mut self) -> (&mut Box<dyn Style>, World<'_>) {
        let size = self
            .root
            .get_viewport()
            .map_or(Vector2::new(1280.0, 720.0), |v| v.get_visible_rect().size);
        (
            &mut self.style,
            World {
                scene: self.args.scene,
                cast: &self.cast,
                root: &mut self.root,
                camera: &mut self.camera,
                figures: &mut self.figures,
                size: (size.x, size.y),
            },
        )
    }

    fn draw(&mut self, t: f32) {
        let (mut f, old) = scene(
            &self.args,
            &self.cast,
            self.show.as_ref(),
            self.reel.as_ref(),
            t,
            self.style.sampling(),
        );
        for i in 0..f.fighters.len() {
            let s = self.style.shape(&f, i);
            self.cast.reshape(&mut f.fighters[i], &s);
        }
        for (i, b) in f.fighters.iter().enumerate() {
            let g = &mut self.figures[i];
            g.node.set_visible(!b.gone);
            self.cast.skin(b, &mut g.pos, &mut g.nrm);
            g.vel.clear();
            if let (Some(o), Some(s)) = (old.get(i), &self.show) {
                // against the unheld pose now, so that poses on twos still know their speed
                let (mut p0, mut p1, mut n) = (vec![], vec![], vec![]);
                self.cast.skin(o, &mut p0, &mut n);
                self.cast
                    .skin(&s.body(i, t, Sampling::default()), &mut p1, &mut n);
                let (a, z) = (
                    o.world,
                    Affine3A {
                        translation: (f.fighters[i].root).into(),
                        ..b.world
                    },
                );
                let back = b.world.inverse();
                g.vel.extend(p0.iter().zip(&p1).map(|(p, q)| {
                    let d = z.transform_point3(*q) - a.transform_point3(*p);
                    (back.transform_vector3(d) * 60.0).clamp_length_max(60.0)
                }));
            } else {
                g.vel.resize(g.pos.len(), Vec3::ZERO);
            }
            let x = &self.fixed[b.who];
            let mut a = VarArray::new();
            a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
            let v: PackedVector3Array = g.pos.iter().map(|p| v3(*p)).collect();
            let n: PackedVector3Array = g.nrm.iter().map(|p| v3(*p)).collect();
            let c3: PackedFloat32Array = g.vel.iter().flat_map(|p| [p.x, p.y, p.z, 0.0]).collect();
            a.set(ArrayType::VERTEX.ord() as usize, &v.to_variant());
            a.set(ArrayType::NORMAL.ord() as usize, &n.to_variant());
            a.set(ArrayType::TEX_UV.ord() as usize, &x.uv.to_variant());
            a.set(ArrayType::CUSTOM0.ord() as usize, &x.c0.to_variant());
            a.set(ArrayType::CUSTOM1.ord() as usize, &x.c1.to_variant());
            a.set(ArrayType::CUSTOM2.ord() as usize, &x.c2.to_variant());
            a.set(ArrayType::CUSTOM3.ord() as usize, &c3.to_variant());
            a.set(ArrayType::INDEX.ord() as usize, &x.index.to_variant());
            let Some(mut m) = g
                .node
                .get_mesh()
                .and_then(|m| m.try_cast::<ArrayMesh>().ok())
            else {
                continue;
            };
            m.clear_surfaces();
            m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a)
                .flags(custom_format())
                .done();
            g.node.set_transform(Transform3D::new(
                Basis::from_diagonal(b.facing, 1.0, 1.0),
                v3(b.root),
            ));
        }
        let e = &f.eye;
        let (right, up) = e.axes();
        let back = (e.pos - e.at).normalize();
        self.camera.set_fov(e.fov);
        self.camera.set_transform(Transform3D::new(
            Basis::from_cols(v3(right), v3(up), v3(back)),
            v3(e.pos),
        ));
        let (style, mut w) = self.split();
        style.frame(&mut w, &f);
    }
}
