# Style `drawn`: brush, ink and gouache, 24 pictures a second

`scripts/render.sh out/x 1920x1080 --style=drawn --fps=24`; `--style=drawn-calm` is reduced flash (no impact pictures). Without Godot, in a
second: `cargo run --release -p gutterglow-drawn --bin sketch -- fight out/x.png t=18.3 n=12 h=450 cols=3` (also `line`, `sheet`).
`tools/plates.sh [name...]` paints the set again.

## How a picture is made
Everything is painted on the processor by one small brush engine (`crates/drawn/src/brush.rs`: filled curves, strokes with pressure and
bristles). Godot hangs the finished sheets in space, moves the camera, adds glow and paper (`style/drawn.rs`, three short shaders).

1. **Exposure sheet** (`film.rs`). The film runs at 24. Each fighter gets a list of drawings: threes when calm, twos in action, ones when a
   joint is faster than 13 m/s. Every contact has its own drawing at the exact moment. Held drawings lean to the slowest moment within reach,
   that is to the key, so in-betweens drop out. The place moves each picture, the drawing holds. The camera runs at 24 too.
2. **The model sits.** The posed mesh, with larger hands, longer arms on contacts and smears, squash on landing and stretch in flight, is
   looked at in about 560 pixels. It is never shown.
3. **Line** (`figure.rs`, `geom.rs`). The outline is blurred (large forms more than hands and cloth), traced, reduced to few points and drawn
   again: straights against curves, corners sharpened. It is cut at the corners into strokes with pressure, taper, overshoot, some of them dry.
   Inner lines stand where one part lies in front of another, as thick as the step is deep, and fade out at the joints.
4. **Light** is three flat paints and the black, each a traced and simplified shape that stops short of the line and sits a little beside
   it. It soaks upwards in tongues with a hot wet edge. Ticks of the brush cross from shade to light.
5. **Effects** (`fx.rs`) are drawn shapes on twos: swooshes, stars, splashes, smoke that grows holes and ends as curls, bolts, flames, focus
   lines. Clash, smash, KO and the two heaviest blows get **one** impact picture: ink, rays, pale figures with black shade.
6. **Set** (`plates.rs`): the Hang, a street whose bottom fell away. A piece of tram viaduct and two ropeway cabins hang on cables. Eight
   plates, laid out in flat shapes, then covered with brush marks from large to small. Still, at different distances from the camera.

## How it differs from drawing by hand
No person drew any of this. It is a 3D figure traced by rules, and an animator will find it out in these places:
- Volumes are too right. The figure turns in true perspective; a draughtsman would cheat it.
- It simplifies, but does not choose. A person leaves out the line that does not matter and puts one where the mesh has none.
- Faces do not act, hands are often mittens, cloth follows a simulation and not an arc.
- Smears are longer limbs, double exposures and swooshes. No drawing is invented from nothing.
- Shapes of shade jump a little between drawings. Mostly that looks like redrawing, sometimes like tracing.

## Cost
A drawing takes 0.1 to 0.2 s on one processor core at 1080p; a whole picture took 0.2 to 0.4 s on four busy cores. That is **too slow for live play as it
is**: a blow would show late. This film is rendered picture by picture. Two ways to a game:
- *Bake*: moves are known in advance, so draw every exposure once into sheets: ink, tones and height as separate channels, colour and fill in
  a shader. A sprite then costs next to nothing; memory is the price. Direction of light, stretch and cloth are baked in with it.
- *Move the tracing to the graphics card* and keep only the strokes on the processor. More work, keeps cloth and stretch free. Not tried.

Effects are light enough to draw live after some care (smaller sheets, only what changed). The set is eight textured quads.

| Rough counting for one fighter, about 45 moves of 8 drawings = 360 drawings | |
| --- | --- |
| this way | mesh, rig, poses as in any 3D game, one row of paint pots, then days of looking and correcting; drawing them all: about a minute |
| this way, 1 in 4 painted over by an animator | 90 drawings at about 1 h: 2 to 3 weeks. The keys gain most |
| by hand: rough, clean, ink, colour at 2 to 4 h each | 700 to 1400 h: 4 to 9 months of one person |

These are estimates, not measurements. A roster of eight by hand is 3 to 6 years of one person's work; a new costume is all of it again.
A stage: a day or two of layout in code or by a painter, painted in seconds.

## Limits
- 24 pictures a second is part of the look. In a game input and movement would run at 60 and only the drawings hold; feet may then slide a
  little within a hold.
- Fighters are sheets: they lie wholly in front of or behind each other, so a fist closes over somebody but never round them.
- Below about 90 pixels the inner lines run together. Outline, eye, mark and colour carry it there.
- The impact pictures are dark ones, one each, never more than two in a second.
