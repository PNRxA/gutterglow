# The base: fighters, fight, camera, styles

One fight, worked out once, drawn in any look. `crates/stage` (pure Rust) knows everything that moves; `crates/client` (gdext) puts it into Godot and gives it to a style.

## Run

```
python3 tools/meshgen/fighters.py [name...]        # meshes -> godot/assets/fighters/*.ggf (numpy scipy scikit-image trimesh fast-simplification mapbox_earcut shapely)
cargo build --release && cargo test --release
scripts/render.sh out/fight --style=plain --mp4=out/animatic.mp4         # 1280x720, 60 fps; also writes out/fight/events.json
scripts/render.sh out/x 640x360 --from=5 --to=7 --fps=20 --sheet=out/x.png --cols=8
scripts/render.sh out/x --times=6.4,15.3,18.0
scripts/render.sh out/heart --style=plain-heart --from=12 --to=20         # light spreads from the chest; build changes above 1
scripts/render.sh out/line 1600x600 --scene=lineup --fill=0|1            # all four on the slab
scripts/render.sh out/poses 1600x900 --scene=sheet --fill=0.4            # key poses
```

Without `--out` (`godot --path godot`) the fight loops live. The script takes `/tmp/brawler.render`, so one render runs at a time, and fails unless Forward+ runs on Vulkan. `LIB=path.so` draws with another build. `<outdir>/f??????.png` is emptied first.

Seconds instead of minutes, without Godot: `cargo run --release --bin peek -- poses vane x.png clay`, `peek fight x.png from=6 to=7 fps=20 cols=8 [close]`, `peek rest x.png`, `peek events x.json`.

## Space

Metres; x right, y up, z towards the camera; the slab's top is y = 0, half width `EDGE` = 8; `PLATFORMS` are (middle x, top y, half width). Fighters are at z = 0 and about 2 m high. A fighter is posed looking to +x with its right side to the camera, and **mirrored** in x to look left (`Body::world` / the node's transform have scale -1; Godot culls correctly, but tangent-like maths in a shader must allow for it).

## A new style

1. `crates/client/src/style/<name>.rs` with a struct that implements `Style`; shaders in `godot/shaders/<name>/`.
2. Two lines in `style/mod.rs`: `mod <name>;` and the arm in `by_name`.

```rust
trait Style {
    fn sampling(&self) -> Sampling;                      // pose_fps: Some(12.0) = drawings on fives, hold_root: also hold the place
    fn shape(&self, &Frame, i) -> Shape;                 // another build at this moment, see below
    fn material(&mut self, who, &Cast) -> Gd<ShaderMaterial>;   // one per figure
    fn setup(&mut self, &mut World);                     // environment, light, stage; nothing exists before
    fn frame(&mut self, &mut World, &Frame);             // every picture
}
```

`World`: `scene` (Fight, Lineup, Sheet; no stage in Sheet), `cast.models[who]` (name, linear `color` and `color2`, `heart`, `mark`, height), `root`, `camera` (already placed), `figures[i]` (node, material, posed `pos`/`nrm`, `vel`), `size`. A second pass (outline, glow) is `material.set_next_pass`, or an own `Layer` filled from `figures[i].pos`. A style that draws everything itself hides the nodes. `kit.rs` has `shader`, `Tris`, `Layer`.

### `Frame`

| | |
| --- | --- |
| `t`, `action_t`, `speed` | video time; action time; 1 normal, 0.16 slow motion, 0.03 hit stop |
| `fighters[i]: Body` | `who`, `root`, `facing`, `world`, `bones` (own space; index by `model.bone("rhand")`), `pose`, `vel`, `fill` 0..1, up to 1.3 in overdraft, `gulp` (light just went in), `hurt` (1 when hit, fades), `charge` 0..1, `change` (the transformation: 0, rises to 1 during the held pose, stays 1), `airborne`, `gone` |
| `hits` | the last 1.6 s: `hit` {kind, attacker, victim, pos, dir, power, stop, blocked}, `age` (video), `action_age`, `frozen` |
| `ribbons` | weapon trails: points (a inner, b outer, age in action seconds, up to 0.16; fade earlier if you like), `thrust` |
| `motes` | id, pos, vel, size, `pull` 0..1 into somebody, `from` whom it was knocked out |
| `events` | everything of the last 0.8 s with its age: dust for `land` `skid` `dash` `step` |
| `blast` | the KO at the border: place, seconds since |
| `eye` | camera: pos, at, fov, roll, `axes()` |

`fighters[0]` is Vane and `[1]` Brunt in the fight only; use `who` for looks. Effects that should stand still in hit stop go by action time.

### Vertex data (every figure)

| | |
| --- | --- |
| `CUSTOM0` | part id (0 body, 1 head, 2 hand, 3 cloth, 4 weapon, 5 scrap, 6 eyes, 7 mark, 8 gear), height in the body 0..1 (one way to compare with `fill`; weapons are 0.5..1 from the grip outwards), distance along the limb 0..1, distance from the bone in m |
| `CUSTOM1` | openness 1..0 (baked creases), seed (differs between strips), **way from the heart** over the skin: 0 chest, 1 at fingertips, toes, crown and cloth ends, weapons go on from 1 to 1.3 (the other way to compare with `fill`), torn end 0..1 along each strip |
| `CUSTOM2` | place in the rest pose, metres: for patterns that stick to the body |
| `CUSTOM3` | velocity in the node's space, m/s: for smears |
| `UV` | ribbons only: along, across |

### `Shape`

`Style::shape` may give a fighter another build at any moment: `arm`, `fore`, `hand`, `finger` (each `[right, left]`), `neck`, `head`, `torso`, `leg`, `thin`, `cloth` (length of all cloth), `strips` (its torn ends on top), `claw` (spreads and hooks the fingers), `reach` (1 longer arms reach further, 0 hands stay and elbows bend). 1 = as built. Limbs are solved again, so feet stand and both hands stay on the pole. `Shape::part(t)` blends in. Bones for more: `rf0a rf0b .. rf3b rtha rthb` and the same with `l`; chains `scarf tail` (Vane), `rag flap0 flap1 cable0 cable1` (Brunt). `ribbons`, hit places and `CUSTOM3` stay those of the normal build: with long arms draw trails from `figures`/`bones` yourself. Values up to about 1.6 for arms and 3 for fingers are tried; `plain-heart` shows it.

## The fight

`fight.rs` is the whole script, in action time; `Clock` lays hit stop and slow motion over it. Poses are in `vane.rs`, `brunt.rs`, `others.rs`; `track.rs` holds keys, eases, runs by distance and standing feet; `body.rs` solves the limbs; `chain.rs` the cloth. The show is worked out at 120 steps a second at start, so any time can be asked for in any order.

Beats (video seconds): 0 opening, 2.8 both run for the light, 5.1 and 5.4 poke/block, 6.1 haymaker misses, 6.4 launcher, 7.1 / 7.5 / 8.0 air combo, 8.3 on the ground, 9.8 grab, 10.7 and 11.3 slams, 11.9 haymaker, 13.0 light rains, 14.9 clash, 16.2 Brunt is full, 16.4-17.1 transformation (held pose, fill 1.0-1.12), then charge to 1.3 with slow motion, 18.5 smash (back to 1.0), 19.9 KO, 20.8 winner, 22.6 end. `Fight::change`, `charge`, `ko` hold the exact action times.

## The reel of wights

`forms.rs` is a second, shorter film (`--scene=forms`): each fighter in turn becomes a wight, then all four. `Reel` is used like `Show`. Every frame has all four in the order of `NAMES`; those who are not in the scene are `gone`. New for styles: `Body::wight` (0..1 if the game decides it, else `None`), `held` (seconds since it was whole), `act` and `aim` (its own attack, 0..1, and the place it is for), `Frame::ghosts` (shapes left behind: the body as it was, and its age). `LOCK=file LP_NUM_THREADS=2` lets two renders run side by side.

## `events.json`

`{duration, half_width, weapons: ["pole","fist"], events: [{t, kind, fighter, power, x, y, dur?}]}`, t in video seconds. Kinds: step jump land dash skid whoosh hit block grab slam dodge pickup fill full spill clash charge launch launcher smash ko win slowmo hitstop transform cloth clatter creak; for wights sway blink lance, unfold flutter shut, rattle skitter whip, undone (silent: somebody is used up). `dur` on charge, slowmo, hitstop, transform. For blows `fighter` is the one who strikes.
