# Style `wight`

Ink-black, engraved figures in a drowned vault. Light starts as a burst at the heart and grows through real branching veins; too much of it lengthens fingers and rags (overdraft) and at last leaves one colour, a skeleton and threads (the wight).

`--style=wight`, or `--style=wight-calm` for softer bursts. In a line-up `--fill` 1.3 shows overdraft, 1.6 the wight.

## How it is made

- `tools/wight/build.py` (17 s a fighter) strews 70,000 points over the skin and joins neighbours. **Veins** are paths of least cost from the heart to 1,700 points spread over the body, cheaper along paths already taken, so they merge like rivers; width comes from the number of ends fed. **Engraving** is evenly spaced tapering strokes traced along the way from the heart, some across, plus hard edges. Both go into an atlas (two 1536² RGBA) as distances. **Bones** (spine, ribs under the skin, limbs, fingers) are geometry on the same skeleton. The longest veins are kept as threads for effects.
- `figure.gdshader`: light makes strokes wider and lets more of them show. Veins follow `fill` ahead of the flesh; over lit flesh the strokes turn dark. The wight's trunk is cut open wherever no vein holds it, with the ribs inside.
- `figure.rs`: `Shape` for claws, neck, limbs, rags; `wrong` turns elbows up and knees back and twitches at 20 Hz. When somebody is struck the skeleton shows for some frames.
- `fx.rs`: threads, shards, cracks, scraps, moths, KO. All are functions of time, without simulation, so any moment can be drawn alone.
- `stage.rs`: everything is built in code. The hanging one swings in the vertex shader and wakes with the wight. The water mirrors the screen.

## Cost for a roster

Cheap: a new fighter is one run of the build script and three colours; shaders are unshaded with two texture reads, no shadows or lights. Stage: one draw for most solid parts, one for the giant, sky, water, lens.

Expensive: 18 MB of textures a fighter without mipmaps (24 with; about 6 compressed as BC7, which is not done yet). Effects are rebuilt on the processor and uploaded each frame; a game would do threads in a compute or vertex shader. Skinning is on the processor as in the base.

A wight is not free in design: every fighter wants its own `Shape` and a look at every move with it.

## Limits

- The two wight moments, their snaps and the way back are timed to this fight (`change`, `charge` and the smash). Hit places and reach are those of the normal build; trails are shifted to the long arm.
- Bones are pushed towards the camera to be seen through the skin, so a bone can show over something close in front of it.
- Threads do not collide, except with the slab's height.
- Vane, Imago and Fray as wights share one generic `Shape`; only Brunt's was looked at in motion.
- Imago keeps its eyespot and everybody the chest sign, although heads are faceless: they are what tells empty fighters apart.
