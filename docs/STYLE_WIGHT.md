# Style `wight`

Ink-black, engraved figures in a drowned vault. Light starts as a burst at the heart and grows through real branching veins; too much of it lengthens fingers and rags (overdraft) and at last leaves one colour, a skeleton and threads (the wight).

`--style=wight`, or `--style=wight-calm` for softer bursts. `--scene=forms` is the film of the wights. In a line-up `--fill` 1.3 shows overdraft, 1.6 the wight.

## How it is made

- `tools/wight/build.py` (17 s a fighter) strews 70,000 points over the skin and joins neighbours. **Veins** are paths of least cost from the heart to 1,700 points spread over the body, cheaper along paths already taken, so they merge like rivers; width comes from the number of ends fed. **Engraving** is evenly spaced tapering strokes traced along the way from the heart, some across, plus hard edges. Both go into an atlas (two 1536² RGBA) as distances. **Bones** (spine, ribs under the skin, limbs, fingers) are geometry on the same skeleton. The longest veins are kept as threads for effects.
- `figure.gdshader`: light makes strokes wider and lets more of them show. Veins follow `fill` ahead of the flesh; over lit flesh the strokes turn dark. The wight's trunk is cut open wherever no vein holds it, with the ribs inside.
- `figure.rs`: `Shape` for claws, neck, limbs, rags; `wrong` turns elbows up and knees back and twitches at 20 Hz. When somebody is struck the skeleton shows for some frames.
- `fx.rs`: threads, shards, cracks, scraps, moths, KO. All are functions of time, without simulation, so any moment can be drawn alone.
- `stage.rs`: everything is built in code. The hanging one swings in the vertex shader and wakes with the wight. The water mirrors the screen.

## The four wights

`forms/<name>.rs`, one `Form` each: `shape` (the build), `bones` (where every joint goes, whatever the pose was), `grow` (what is added to the mesh). A form sees only `State`: how far gone, for how long, its attack 0..1 and the place it is for. Nothing in it knows a film or a level.

| | silhouette | motion | attack |
| --- | --- | --- | --- |
| Vane, the gallows | 4 m tall on one leg, neck drawn out, pole as a third leg, the sign a broken halo, strips that float | sways too slowly, then is somewhere else; an empty shape stays and comes down | the pole goes level and out to 7 m |
| Brunt, the puppet | long arms, strings, halo of shards | pulled about in jerks | his smash |
| Imago, the last moult | four torn wings 7 m across, the body limp in the middle | flutters in fits; 16 eyes open one after the other, blink and follow the prey | the wings shut to a bud with a seam of teeth, then burst open with moths |
| Fray, the spine | on all fours, vertebrae out, six ribs as legs, a bone whip over the back | runs in bursts; the body turns under a head that stays | the whip coils round somebody and pulls him in |

Feet of Fray's legs are worked out from the way covered, so they stand still on the ground at any speed. Imago's wing veins are grown once at the start. `--style=wight-shapes` draws black shapes only.

To use it in a game: set `Body::wight`, count `held`, run `act` from 0 to 1 over the attack and give `aim`. Marks in `act`: Vane strikes at 0.40-0.47, Imago shuts at 0.43-0.50 and opens at 0.70, Fray's whip lands at 0.40 and has coiled at 0.53. Keep a copy of the body when Vane jumps and hand it on in `ghosts`.

## Cost for a roster

Cheap: a new fighter is one run of the build script and three colours; shaders are unshaded with two texture reads, no shadows or lights. Stage: one draw for most solid parts, one for the giant, sky, water, lens.

Expensive: 18 MB of textures a fighter without mipmaps (24 with; about 6 compressed as BC7, which is not done yet). Effects are rebuilt on the processor and uploaded each frame; a game would do threads in a compute or vertex shader. Skinning is on the processor as in the base.

A wight is the dear part: 200 to 500 lines of code each, for bones, growth and one attack. Imago's wings are the heaviest (about 4,000 triangles and several hundred lines of light, rebuilt each frame).

## Limits

- The two wight moments, their snaps and the way back are timed to this fight (`change`, `charge` and the smash). Hit places and reach are those of the normal build; trails are shifted to the long arm.
- Bones are pushed towards the camera to be seen through the skin, so a bone can show over something close in front of it.
- Threads do not collide, except with the slab's height.
- Each wight has one pose system: standing, moving, one attack. Jumps, being hit and being thrown as Vane, Imago or Fray are not made; they would slide in their own stance.
- Hit areas are not made: the needle, wings and whip are pictures.
- Imago's wings pass through platforms; the reel has none for that reason.
- Imago keeps its eyespot until it is a wight, and everybody the chest sign, although heads are faceless: they are what tells empty fighters apart.
