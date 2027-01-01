# Audio

**Nobody has listened to any of this yet.** The takes were chosen, and the files checked, by measurement and spectrogram only. That finds a
silent, clipped, late or badly looped file; it does not find an ugly one or one that sounds like something else. Listen before release.

Files: `godot/assets/audio/<category>/<name>[_NN].ogg`, 44.1 kHz. `manifest.json` there lists every sound with its files (variants), use,
seconds, `volume_db` (suggested level), prompt, and for loops `loop_start_s`: play to the end, then go on from there; the seam is baked in.
Effects are mono, the two beds stereo. Within a category the files are matched to one loudness.

| Sound | Files | When |
| --- | --- | --- |
| `move/step_light`, `step_heavy` | 4, 4 | footstep on wet concrete; on wet metal |
| `move/jump`, `land_light`, `land_heavy`, `dash`, `skid`, `dodge`, `cloth` | 3 each | as named; `dodge` is in the air |
| `swing/light`, `swing/heavy` | 4, 4 | pole; scrap fist |
| `hit/light`, `medium`, `heavy` | 4 each | a blow lands |
| `hit/block`, `launcher`, `slam`, `grab` | 3 each | blocked; sends up; ground slam; grab |
| `light/pickup` | 8 | a mote. Not variants but notes: D6 F6 G6 A6 C7 D7 F7 G7. Play the next one with each pickup of a run |
| `light/fill`, `full`, `spill` | 3, 1, 3 | a step fuller; full: ignition; light lost |
| `light/clash` | 1 | loop, 4 s: two full fighters locked |
| `light/charge` | 2 | 1.6 s rising, its peak is its end: the blow follows |
| `big/impact`, `launch`, `ko`, `win` | 3, 3, 2, 1 | the huge hit; being sent away; over the border; victory |
| `big/transform` | 2 | a fighter becomes a wight: wood and wire strain for 0.28 s, then it breaks |
| `wight/vane_creak`, `vane_gone`, `vane_lance` | 3, 3, 2 | Vane as a wight sways; is suddenly somewhere else; the long needle |
| `wight/imago_unfold`, `imago_flutter`, `imago_shut` | 2, 3, 2 | Imago's wings come out; flutter; shut like a mouth |
| `wight/fray_rattle`, `fray_skitter`, `fray_whip` | 3, 3, 2 | Fray's bones; many legs in a burst; the bone whip |
| `weapon/pole_clatter`, `scrap_creak` | 3, 3 | the weapons themselves |
| `ambience/rainy_night` | 1 | loop, 28 s: rain, distant city, neon hum |
| `music/fight` | 1 | 140 BPM, D minor by measurement, 28 bars (48 s). Full from the first beat; bars 5 to 28 repeat |

Most effects are layers of takes. The low thump of the blows is a sine made by `build.py`. There are no voices.

## A video's sound
`tools/mix.py events.json out.wav [--mux in.mp4 out.mp4]`. Its `--help` has the event format and the kinds it knows.

## Making and changing
`tools/audiogen/README.md`. Checks: `python3 tools/audiogen/measure.py --table`.

## Licence
Read on 2026-12-31. A reading of the terms, not legal advice. The account is on the paid Pro plan.

- [Sound effects](https://elevenlabs.io/sound-effects-terms) (updated 18 December 2026): use in games and videos is allowed, commercially if the
  plan allows it, but only **combined with other material**. Not to be sold, licensed or distributed on its own, made available "as isolated
  audio files or samples", or as part of a sound library or other collection of sounds.
- [Music](https://elevenlabs.io/music-terms) (updated 9 October 2026), Pro plan: online and offline commercial use except film, TV, radio and
  "Studio Games". An indie game is allowed: under $500,000 revenue since release, from somebody whose games made under $1,000,000 in the last
  financial year. A "Music Library", a collection others can download for their own content, is forbidden.

**Not settled by the terms:** whether plain `.ogg` files in a public repository count as "isolated audio files". The terms do not mention source
repositories. The owner decided to keep them here; `LICENSE-AUDIO.md` grants nobody any use outside the game.

## Credits spent
`tools/audiogen/ledger.json`: 285 takes, 7,201 credits. The music's share (2,644) is reckoned at 13.75 credits a second, because the
service does not report it.
