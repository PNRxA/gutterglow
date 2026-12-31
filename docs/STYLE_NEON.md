# Style `neon`: Dead neon

Black figures that carry a drawing of bent glass tubes. Light switches the drawing on, line after line.

`--style=neon`; `--style=neon-calm` is reduced flash (signs of blows dimmer, nothing takes turns).

## How it is made

- **The drawing** (`tools/signs/signs.py`, one short table a fighter, 18 to 27 lines). The order of the table is the order of lighting: gesture first,
  then the near contour, then the far limbs in the second gas, then weapon, cloth, trims. Eye and mark never go out. A point sits on a limb
  ("half way down the thigh, in front"), on one bone, or beside a row of cloth bones.
- **It stays a drawing.** Points on limbs slide towards the outline as the camera sees it (`sign.rs`, `hug`), so a line is a contour from every
  side and never a skeleton. On matt black nobody sees it slide. Curves go through the points after posing, so tubes bend and do not crease.
- **Glass** (`glass.rs`, `tube.gdshader`): swept tubes with caps, clamps and painted joints, never thinner than two pixels. White core, coloured skin,
  a soft band for the halo, the engine's glow on top.
- **Black body** (`body.gdshader`): up to 64 lit pieces of the drawing light their own body in the pixel shader. The deck mirrors 96 of them.
- **Light painting** (`fx.rs`, `trails`): poses of the last 0.13 to 0.35 s of action time on a fixed grid; whole drawings now and then, a thin sheet
  between them. The weapon burns during a blow even when empty.
- **Blows** are signs: a star, a fan of arcs, half a star on the ground, the casino front of the smash, each lighting in order, going dark, falling as dead glass.
  The giant is the same drawing, 1.6 to 2.2 times as large, eight drawings a second.
- **Yard** (`stage.rs`): all built in code. The wheel, an eye, a fish and the bulbs answer blows of 0.55 and more.

Tuning without Godot, in a second: `cargo test --release -p gutterglow-client sketch -- --ignored` draws all signs on key poses into `out/`.

## Cost for a roster

Cheap: a new fighter is mesh and poses as in every style, plus one table and two colours. No textures at all. Tubes are 5,000 to 8,000 vertices a fighter before
fittings. Shaders are unshaded; no engine lights, no shadow maps. The same table gives trails, giant, KO sign, and could give icons and menus.

The work is in drawing the table well: placing the lines, then looking at every move.

Expensive: the loop over 64 pieces in the body's pixels and 96 on the deck (fewer for distant cameras). Trails draw a fighter up to 38 times from
new poses. Everything is rebuilt on the processor each picture and uploaded; a game would bend tubes in a vertex or compute shader.

## Limits

- No measurement on a real graphics card: only llvmpipe on four cores was at hand.
- Trails and the ignition stutter ask the finished fight for its past (`Show`). A game needs a short ring buffer of poses and fill instead.
- The giant, its rings and the KO sign are timed to this fight's `change`, `charge` and `ko`. The KO sign is moved 3 m inwards to be in the picture.
- Contour sliding is worked out for the camera. With split screen the tubes would have to be bent once for each view.
- Tubes do not collide with the body: an arm across the chest can cut through a line, and in deep crouches some lines are hidden.
- The pictures of big blows are busy. With four full fighters the signs would need to be smaller and shorter.
- For deuteranopes Brunt and Fray are both yellow when full; shape and mark tell them apart, not colour.
- Imago and Fray were looked at in poses only, not in a fight.
