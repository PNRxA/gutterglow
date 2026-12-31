# audiogen

Makes everything in `godot/assets/audio/` with the ElevenLabs API. What the sounds are: `docs/AUDIO.md`. The scripts and prompts are MIT;
the audio is not (`LICENSE-AUDIO.md`). Needs Python 3, numpy, scipy and ffmpeg with libvorbis.

1. `prompts.json`: prompt, seconds and number of takes of every sound.
2. `generate.py <prefix>...` buys the missing takes into `out/audiogen/raw/` (not in git) and writes each into `ledger.json`.
   `--dry-run` shows the price first; it refuses to pass `--budget` (15,000) in total.
3. `build.py [prefix]...` turns takes into game files and writes the manifest. `RECIPES` says which take became what.
4. `measure.py [--table]` checks every file and exits 1 on an outlier.

Generation is not repeatable. Without the raw takes `build.py` cannot run; buying them again gives different sounds, so the take numbers in
`RECIPES` have to be chosen anew.

No key is sent or stored: the project's cloud environment adds it. Elsewhere set `ELEVENLABS_API_KEY`. Prompts name no artist, person, game
or brand.
