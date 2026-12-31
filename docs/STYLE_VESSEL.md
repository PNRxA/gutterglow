# Vessel

Fighters are vessels of cracked black glass, the light they collect is a liquid in them. Basin Nine: a piece cut out of a ship's deck hangs in chains over a flooded dock, on a wet night, behind it the ship it came from, still being cut.

`--style=vessel`; `--style=vessel-calm` is the same with `reduced_flash` (weaker light from blows, blast and hurt). Code in `crates/client/src/style/vessel/`, shaders in `godot/shaders/vessel/`. No textures: one 64³ noise volume is made at start.

## How it is made

- **Glass** (`glass.gdshader`): opaque, one pass. Plates are a 3D Voronoi pattern in the rest pose, so they stick to the body; each leans its own way and carries ripples of the break. Dirt, smears, finger marks, beads and running water change roughness and normal. Reflections come from a written-out yard (flood bank, tubes, a gap, a window), not from a probe.
- **Liquid**: seven steps along the refracted view ray through a volume whose thickness is the vertex's distance from its bone. Two inks, wisps, bubbles, hot core. The surface is a level plane in the world. Its height is found on the processor: as much of the body lies below it as `fill` says, so a hanging arm fills and a raised one empties. A spring on the body's acceleration tilts it.
- **Damage**: every blow opens seams and leaves a web at its place; overdraft opens holes and lifts the same plates off the mesh (`shards.rs`). At the KO all plates fly.
- **Loose liquid** (`fluid.rs`): drops, bands and sheets are drawn as soft spots into a picture of half size; `fluid.gdshader` cuts one skin out of the sum, with refraction and glints. What lands is written into a 640 x 236 map that the deck reads.
- **Deck**: planar mirror of half size, spread where the steel is rough, rain rings in the pools.
- **Air**: haze round each lamp in closed form in every shader, drifting sheets, beams; 2600 drops of rain moved in the vertex shader, which hang in the air in slow motion.

Colour keeps its hue as it gets brighter and turns white only when very hot (`neon`).

## Cost

Not measured on a real graphics card; only lavapipe was at hand. Estimates:

- Cheap: a further fighter needs no drawing of its own, only colours and the base mesh. Stage, rain and drops are few triangles.
- Dear: the glass shader (27 cells of Voronoi, 7 steps, up to 16 lights) in close-ups; bake the plates into a texture per fighter for weak cards. The mirror draws figures and yard a second time. The field picture costs fill in the great blows.
- On the processor: skinning (the base), a sort of the vertices for the level, the drops. Move skinning to the card and read the level from a small table of volumes per bone.

## Staged, and limits

- The drops, slosh and drips are worked out from the finished fight at start. The same rules can run live, but that is not written.
- Loose liquid has no depth: it always lies over the fighters, and it is missing in the deck's mirror.
- No depth of field: it would blur the liquid too, for the same reason. Haze separates the layers instead.
- Thin parts (cloth, weapons, scrap) are not filled; they take light up from the heart outwards.
- The glass is not see-through when empty. Nothing behind a fighter shows through it.
- The splinters round the winner come from the KO 23 m away: staged.
- In the largest splashes the one who is hit is covered for some frames.
