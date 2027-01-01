#!/usr/bin/env python3
"""Puts the sounds of a recorded fight together from its events.

  mix.py events.json out.wav                       48 kHz stereo wav, about -16 LUFS, peaks below -1 dBTP
  mix.py events.json out.wav --mux in.mp4 out.mp4  and the same as AAC under the video, whose picture is copied

events.json: {"duration": s, "events": [{"t": s, "kind": "...", "fighter": 0|1, "power": 0..1, "x": m, "y": m}]}
All times are times of the finished video. Only t and kind are needed. KINDS lists what is known; anything else is reported and skipped.
`power` picks the size: up to .4 light, up to .75 medium, above that heavy; two sizes: heavy from .5.

Optional, at the top: "weapons": ["pole", "fist"] (who carries what, so that swings and steps are light or heavy whatever
their power), "half_width": metres from the middle to the edge of the picture (12), "music": false, "seed": 1.
Optional, in an event: "dur": seconds (how long a clash, a charge, a hitstop or a slowmo lasts), "volume_db": louder or quieter.
Without "dur" a charge ends with the next blow of its fighter and a clash with the next blow of anybody.

Slow motion ({"kind": "slowmo", "dur": s, "power": 1 = slowest}): movement and swings in it are played lower and slower, music
and rain go dull and quiet; blows, light and KO keep their attack and pitch. {"kind": "hitstop", "dur": s}: music, rain and what was
already sounding of steps and swings drop away for that long. Neither has a sound of its own.

The same events give the same mix. Needs numpy, scipy, ffmpeg.
"""
import argparse, json, os, re, subprocess, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "audiogen"))
import dsp  # noqa: E402
from dsp import SR  # noqa: E402

GODOT = os.path.join(HERE, "..", "godot")
SOUNDS = json.load(open(os.path.join(GODOT, "assets", "audio", "manifest.json")))["sounds"]
LOUDNESS, PEAK = -16.0, -1.8  # the AAC encoder adds some peak: this leaves it room
two = lambda a, b: lambda p: [a if p < .5 else b]  # noqa: E731
three = lambda a, b, c: lambda p: [a if p <= .4 else b if p <= .75 else c]  # noqa: E731
one = lambda *names: lambda p: list(names)  # noqa: E731
KINDS = {
    "step": two("move/step_light", "move/step_heavy"), "land": two("move/land_light", "move/land_heavy"),
    "jump": one("move/jump"), "dash": one("move/dash"), "skid": one("move/skid"), "dodge": one("move/dodge"), "cloth": one("move/cloth"),
    "whoosh": two("swing/light", "swing/heavy"),
    "hit": three("hit/light", "hit/medium", "hit/heavy"), "block": one("hit/block"), "grab": one("hit/grab"),
    "launcher": one("hit/launcher"), "slam": one("hit/slam"),
    "pickup": one("light/pickup"), "fill": one("light/fill"), "full": one("light/full"), "spill": one("light/spill"),
    "clash": one("light/clash"), "charge": one("light/charge"),
    "smash": one("big/impact"), "launch": one("big/launch"), "ko": one("big/ko"), "win": one("big/win"),
    "clatter": one("weapon/pole_clatter"), "creak": one("weapon/scrap_creak"),
    # wights: the change itself; Vane sways, is gone, strikes; Imago's wings; Fray's bones
    "transform": one("big/transform"), "sway": one("wight/vane_creak"), "blink": one("wight/vane_gone"), "lance": one("wight/vane_lance"),
    "unfold": one("wight/imago_unfold"), "flutter": one("wight/imago_flutter"), "shut": one("wight/imago_shut"),
    "rattle": one("wight/fray_rattle"), "skitter": one("wight/fray_skitter"), "whip": one("wight/fray_whip"),
}
SAME = {"swing": "whoosh", "impact": "smash", "throw": "launch", "air_dodge": "dodge", "footstep": "step"}
SILENT = {"slowmo", "hitstop", "undone"}
WEIGHED = {"step", "land", "whoosh"}  # light or heavy by who does it, if "weapons" says so
BLOWS = {"hit", "block", "launcher", "slam", "smash", "ko", "grab"}
# How far the music steps back (dB) and for how long (s), at full power.
DUCK = {"hit": (4, .25), "launcher": (4, .3), "slam": (6, .5), "smash": (10, .9), "ko": (12, 1.3), "full": (6, .7), "clash": (4, 0), "charge": (3, 0), "win": (12, 3),
        "transform": (9, 1.0), "lance": (6, .5), "shut": (8, .7), "whip": (6, .5)}
cache = {}


def load(name, i):
    if (name, i) not in cache:
        path = os.path.join(GODOT, SOUNDS[name]["files"][i].removeprefix("res://"))
        cache[name, i] = dsp.decode(path, 2 if name.startswith(("music", "ambience")) else 1)
    return cache[name, i]


def looped(name, n):
    x, s = load(name, 0), SOUNDS[name]
    part = x[int(s["loop_start_s"] * SR):]
    return np.concatenate([x] + [part] * max(0, -(-(n - len(x)) // len(part))))[:n]


def lower(x, ratio):
    return np.interp(np.arange(0, len(x) - 1, ratio), np.arange(len(x)), x)


def number(e, key, default):
    try:
        v = float(e.get(key, default))
        return v if np.isfinite(v) else default
    except (TypeError, ValueError):
        return default


def dip(curve, t, db, seconds, attack=.015, release=.35):
    """Lowers a gain curve (dB, 1 ms a step) at t: down in `attack`, held, back up in `release`."""
    k = np.arange(len(curve)) / 1000 - t
    np.minimum(curve, -db * np.clip(np.minimum(k / attack + 1, 1 - (k - seconds) / release), 0, 1), out=curve)


def gain(curve, n):
    return 10 ** (np.interp(np.arange(n) / SR, np.arange(len(curve)) / 1000, curve) / 20)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("events")
    ap.add_argument("out")
    ap.add_argument("--mux", nargs=2, metavar=("IN.mp4", "OUT.mp4"))
    a = ap.parse_args()
    book = json.load(open(a.events))
    n, half = int(float(book["duration"]) * SR), float(book.get("half_width", 12))
    weapons, rng, unknown, events = book.get("weapons", []), np.random.default_rng(int(book.get("seed", 1))), {}, []
    for e in book["events"]:
        kind = SAME.get(e.get("kind"), e.get("kind"))
        if kind not in KINDS and kind not in SILENT:
            unknown[kind] = unknown.get(kind, 0) + 1
            continue
        t = number(e, "t", -1)
        if not 0 <= t < n / SR:
            print(f"warning: {kind} at t={e.get('t')} is outside the {n / SR:.2f} s: skipped", file=sys.stderr)
            continue
        events.append({"t": t, "kind": kind, "who": e.get("fighter", 0), "power": min(1, max(0, number(e, "power", .5))), "dur": max(0, number(e, "dur", 0)),
                       "x": number(e, "x", 0), "volume_db": number(e, "volume_db", 0)})
    for kind, count in unknown.items():
        print(f"warning: unknown kind {kind!r}, {count} times: no sound for it", file=sys.stderr)
    events.sort(key=lambda e: e["t"])
    slow = [e | {"dur": e["dur"] or .5} for e in events if e["kind"] == "slowmo"]
    stops = [e | {"dur": e["dur"] or .1} for e in events if e["kind"] == "hitstop"]

    # "motion" is what stands still in a hit-stop: steps, cloth, swings. "blows" is everything else.
    bus = {"motion": np.zeros((n, 2)), "blows": np.zeros((n, 2))}
    music_db, bed_db, motion_db = [np.zeros(int(n / SR * 1000) + 2) for _ in range(3)]
    last, run = {}, {}  # the variant each sound had last; the pickups each fighter has in a row
    for e in events:
        kind, t, power = e["kind"], e["t"], e["power"]
        if kind in SILENT:
            continue
        size = power
        if kind in WEIGHED and isinstance(e["who"], int) and 0 <= e["who"] < len(weapons):
            size = 1 if weapons[e["who"]] == "fist" else 0
        if kind in DUCK:
            d, s = DUCK[kind]
            dip(music_db, t, d * (.4 + .6 * power), s * (.5 + .5 * power))
        for name in KINDS[kind](size):
            count = len(SOUNDS[name]["files"])
            level = SOUNDS[name]["volume_db"] + e["volume_db"] + (4 * (power - .5) if name.startswith(("hit/", "move/", "swing/")) else 0)
            if name == "light/pickup":  # a run of them rises; a pause starts it again
                before, i = run.get(e["who"], (-9, -1))
                i = min(i + 1, count - 1) if t - before < 2 else 0
                run[e["who"]] = (t, i)
            else:
                i = int(rng.integers(count))
                if count > 1 and i == last.get(name):
                    i = (i + 1) % count
                last[name] = i
            if kind in ("clash", "charge"):
                ends = [o["t"] for o in events if o["t"] > t + .05 and (o["kind"] in BLOWS and (kind == "clash" or o["who"] == e["who"]))]
                s = e["dur"] or min([ends[0] - t] if ends else [1.6], default=1.6)
                s = min(s, 8, n / SR - t)
                if kind == "clash":
                    x = dsp.fades(looped(name, int(s * SR)), .01, .06)
                else:  # its peak is its end: a short charge starts later in the sound, a long one is held at the top
                    x = load(name, i)
                    x = x[-int(s * SR):] if s * SR <= len(x) else lower(x, max(.5, len(x) / (s * SR)))
                    x = dsp.fades(x, .02, .015)
                dip(music_db, t, DUCK[kind][0], s)
            else:
                x = load(name, i)
            motion = name.startswith(("move/", "swing/", "weapon/"))
            if motion:
                x = lower(x, rng.uniform(.96, 1.04))
                for s in slow:
                    if s["t"] <= t < s["t"] + s["dur"]:
                        x = lower(x, 1 - .45 * s["power"])
                        break
            place = min(1, max(-1, e["x"] / half))
            angle = (place * .6 + 1) * np.pi / 4  # never all the way to one side
            level -= 2 * abs(place)
            k = int(t * SR)
            x = x[:n - k]
            bus["motion" if motion else "blows"][k:k + len(x)] += x[:, None] * (np.array([np.cos(angle), np.sin(angle)]) * 10 ** (level / 20))

    for s in slow:
        for curve, d in ((music_db, 7), (bed_db, 6)):
            dip(curve, s["t"], d * s["power"], s["dur"], .08, .4)
    for s in stops:
        for curve, d in ((music_db, 9), (bed_db, 9), (motion_db, 18)):
            dip(curve, s["t"], d, s["dur"], .004, .05)

    bed = looped("ambience/rainy_night", n) * 10 ** (SOUNDS["ambience/rainy_night"]["volume_db"] / 20)
    music = looped("music/fight", n) * 10 ** (SOUNDS["music/fight"]["volume_db"] / 20) if book.get("music", True) else np.zeros((n, 2))
    if slow:  # dull while time is slow
        wet = np.zeros(int(n / SR * 1000) + 2)
        for s in slow:
            dip(wet, s["t"], min(1, s["power"] * 1.5), s["dur"], .08, .4)
        w = -np.interp(np.arange(n) / SR, np.arange(len(wet)) / 1000, wet)[:, None]
        music, bed = [x * (1 - w) + dsp.lowpass(x, 500) * w for x in (music, bed)]
    y = bus["blows"] + bus["motion"] * gain(motion_db, n)[:, None] + music * gain(music_db, n)[:, None] + bed * gain(bed_db, n)[:, None]
    y = dsp.fades(y, .005, min(.6, n / SR / 4))

    dry = y
    level = LOUDNESS - dsp.integrated(y)
    for _ in range(4):  # the limiter takes a little loudness away: ask for it again
        y = dsp.limit(dry * 10 ** (level / 20), PEAK - .3)
        level += LOUDNESS - dsp.integrated(y)
    y = y * 10 ** (min(0, PEAK - dsp.true_peak(y)) / 20)
    os.makedirs(os.path.dirname(os.path.abspath(a.out)), exist_ok=True)
    subprocess.run(["ffmpeg", "-y", "-v", "error", "-f", "f32le", "-ar", str(SR), "-ac", "2", "-i", "-", "-ar", "48000", "-c:a", "pcm_s16le",
                    "-map_metadata", "-1", "-fflags", "+bitexact", a.out], input=y.astype(np.float32).tobytes(), check=True)
    check(a.out)
    if a.mux:
        subprocess.run(["ffmpeg", "-y", "-v", "error", "-i", a.mux[0], "-i", a.out, "-map", "0:v:0", "-map", "1:a:0", "-c:v", "copy",
                        "-c:a", "aac", "-b:a", "256k", "-movflags", "+faststart", a.mux[1]], check=True)
        check(a.mux[1])


def check(path):
    r = subprocess.run(["ffmpeg", "-hide_banner", "-i", path, "-map", "0:a", "-af", "ebur128=peak=true", "-f", "null", "-"], capture_output=True, text=True, check=True).stderr
    r = r[r.rindex("Summary:"):]
    loud, peak = float(re.search(r"I:\s+(-?[\d.]+|-inf)", r)[1]), float(re.search(r"Peak:\s+(-?[\d.]+|-inf)", r)[1])
    print(f"{path}: {loud:.1f} LUFS, {peak:.1f} dBTP")
    if peak > -1 or abs(loud - LOUDNESS) > 1:
        print(f"warning: wanted {LOUDNESS:.0f} LUFS and at most -1 dBTP", file=sys.stderr)


if __name__ == "__main__":
    main()
