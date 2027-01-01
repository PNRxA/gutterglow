#!/usr/bin/env python3
"""Raw takes -> the files in godot/assets/audio/ and their manifest.json.

  build.py                    everything
  build.py light/ hit/block   names with these prefixes

RECIPES is the record of which take became which file and what was done to it. Effects are mono, matched
by their loudest 400 ms per category; what is still to be quieter in play has a volume_db in the manifest.
The two beds are stereo, matched by integrated loudness, and their loop is baked in: play from 0 to the
end, then go on from loop_start_s.
"""
import glob, json, os, sys
import numpy as np
import dsp
from dsp import SR

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
RAW = os.path.join(ROOT, "out", "audiogen", "raw")
OUT = os.path.join(ROOT, "godot", "assets", "audio")
CEILING = -2.0  # dBTP aimed at before the Vorbis encoder, which overshoots a little
TARGET = {"move": -24, "swing": -22, "hit": -18, "light": -20, "big": -14, "weapon": -22, "wight": -19, "ambience": -26, "music": -18}
used = set()


def take(name, n, hp=40, lp=None, head=-26, tail=-48, ratio=1.0, max_s=None, fade=0.04):
    """One take, high-passed, cut to where it starts (`head` dB below its peak), `ratio` times as fast."""
    used.add(name)
    x = dsp.highpass(dsp.decode(os.path.join(RAW, f"{name}.{n}.mp3")), hp)
    if lp:
        x = dsp.lowpass(x, lp)
    if ratio != 1:
        x = dsp.speed(x, ratio)
    x = dsp.trim(x, head, tail, fade)
    if max_s:
        x = dsp.fades(x[:int(max_s * SR)], 0, min(fade * 3, max_s / 2))
    return x / np.abs(x).max()


def strike(name, n, **kw):
    """A take that has to hit at once: cut close to its attack."""
    return take(name, n, **{"head": -13, **kw})


def mix(*parts):
    """(gain, sound[, seconds later]) added up."""
    at = [int((p[2] if len(p) > 2 else 0) * SR) for p in parts]
    y = np.zeros(max(a + len(p[1]) for a, p in zip(at, parts)))
    for a, p in zip(at, parts):
        y[a:a + len(p[1])] += p[0] * p[1]
    return y


def thump(hz, end, seconds):
    """The low end of a blow, made here: a sine that drops from hz to end and dies away."""
    t = np.arange(int(seconds * SR)) / SR
    f = end + (hz - end) * np.exp(-t / (seconds * 0.12))
    x = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / (seconds * 0.28))
    return dsp.fades(np.tanh(1.6 * x), 0.001, seconds * 0.2)


def bend(x, a, b):
    """Speed (and pitch) going from a to b over the sound."""
    pos = np.cumsum(np.linspace(a, b, int(len(x) / ((a + b) / 2))))
    return np.interp(pos[pos < len(x) - 1], np.arange(len(x)), x)


def chime(hz):
    """The mote's glass note, tuned: the strongest partial of take 5 at hz, with a little of take 3 an octave above."""
    def one(n, to):
        x = take("light/pickup", n, hp=150)
        return dsp.speed(x, to / dsp.partials(x, 1, 1500, 0.02, 0.4)[0][0])
    y = mix((1, one(5, hz)), (0.3, one(3, 2 * hz)))[:int(0.6 * SR)]
    return dsp.fades(y, 0.0005, 0.25)


def growl(n, seconds, a, b, lp=2500):
    x = take("light/charge", n, lp=lp)
    x = bend(np.concatenate([x[2000:-6000]] * 4), a, b)[:int(seconds * SR)]
    return x / np.abs(x).max()


def hit_medium(n, crack):
    return mix((1, strike("hit/medium", n)), (0.5, strike("hit/heavy", crack, hp=900, max_s=0.25)), (0.5, thump(120, 48, 0.28)))


def hit_heavy(n):
    return mix((1, strike("hit/heavy", n)), (0.8, thump(95, 40, 0.5)))


def launcher(n):
    up = bend(take("move/dash", 5, hp=150), 0.7, 1.7)
    return mix((1, strike("hit/launcher", n)), (0.4, thump(100, 45, 0.3)), (0.4, up, 0.03))


def fill(n, notes):
    x = take("light/fill", n, lp=6500, ratio=0.85, max_s=0.8, fade=0.1)
    x = x * np.minimum(1, np.exp(-(np.arange(len(x)) / SR - 0.3) / 0.25))
    hum = growl(10, 0.6, 0.9, 1.3, 1500) * np.hanning(int(0.6 * SR))
    return mix((0.6, x), (0.5, hum), *[(0.45, chime(f), 0.06 * i) for i, f in enumerate(notes)])


def full():
    glow = take("light/fill", 11, lp=6000, ratio=0.7, fade=0.3)
    glow = glow * np.exp(-np.arange(len(glow)) / SR / 0.5)
    hum = growl(12, 1.5, 0.8, 1.5) * np.exp(-((np.arange(int(1.5 * SR)) / SR - 0.45) / 0.45) ** 2)
    return mix((1, strike("light/full", 3)), (0.9, strike("big/impact", 2, max_s=0.6)), (0.8, thump(110, 45, 0.6)), (0.45, glow), (0.6, hum),
               *[(0.4, chime(f), 0.08 + 0.07 * i) for i, f in enumerate((1174.66, 1760.0, 2349.32))])


def spill(n):
    x = take("light/spill", n, hp=200, lp=8000, ratio=0.85, head=-14)
    return mix((1, x), *[(0.35, chime(f), 0.02 + 0.075 * i) for i, f in enumerate((2793.83, 2093.0, 1567.98, 1174.66))])


def charge(n, low):
    """Rises to its peak and stops there: the blow follows."""
    s = 1.6
    whine = take("light/charge", n, lp=5000, ratio=0.55)[-int(s * SR):]
    t = np.arange(int(s * SR)) / SR / s
    x = 0.45 * whine + growl(low, s, 0.6, 1.9, 4000)
    return dsp.fades(x * (0.12 + 0.88 * t ** 1.6), 0.004, 0.015)


def transform(n, crack):
    """Strain first, then it gives way: the break comes 0.28 s in, under it a fall into the deep."""
    strain = take("wight/vane_creak", 5, hp=90, ratio=0.62, max_s=0.5, fade=0.05)
    strain = strain * np.linspace(0.3, 1, len(strain)) ** 1.5
    return mix((0.55, strain), (1, strike("big/transform", n), 0.28), (0.5, take("big/transform", crack, hp=400, lp=9000), 0.24),
               (0.45, take("wight/imago_unfold", 5, hp=120, lp=7000), 0.34), (0.9, thump(70, 27, 1.3), 0.28))


def whip(n, rattle):
    return mix((1, strike("wight/fray_whip", n)), (0.55, take("wight/fray_rattle", rattle, hp=300, ratio=1.25), 0.10), (0.4, thump(110, 50, 0.25)))


def ko(n, low):
    x = strike("big/ko", n, lp=9000)
    x = x * np.exp(-np.arange(len(x)) / SR / 0.8)
    rain = [(0.25, chime(f), 0.35 + 0.11 * i) for i, f in enumerate((3135.96, 2793.83, 2349.32, 2093.0, 1760.0, 1567.98, 1396.91, 1174.66))]
    return mix((1, x), (0.9, strike("big/impact", low)), (0.9, thump(90, 32, 1.1)), *rain)


def clash():
    """A 4 s loop: three takes one after the other, over the same an octave lower and a deep growl."""
    def chain(ratio, *ns):
        k, y = int(0.25 * SR), None
        t = np.linspace(0, np.pi / 2, k)
        for n in ns:
            x = take("light/clash", n, hp=80, lp=7000)[2000:-3000]
            x = dsp.speed(x / np.sqrt((x ** 2).mean()), ratio)
            y = x if y is None else np.concatenate([y[:-k], y[-k:] * np.cos(t) + x[:k] * np.sin(t), x[k:]])
        return y[:int(4.3 * SR)]
    g = growl(12, 4.3, 1, 1)
    y = 0.5 * chain(1, 4, 3, 2) + chain(0.5, 3, 4) + 0.9 * g / np.sqrt((g ** 2).mean())
    return loop(y, 0.3)


def loop(x, xf):
    k = int(xf * SR)
    t = np.linspace(0, np.pi / 2, k).reshape((-1,) + (1,) * (x.ndim - 1))
    y = x[k:].copy()
    y[-k:] = y[-k:] * np.cos(t) + x[:k] * np.sin(t)
    return y


def ambience():
    used.add("ambience/rainy_night")
    used.add("ambience/neon_hum")
    rain, hum = [dsp.highpass(dsp.decode(os.path.join(RAW, f"ambience/{n}.mp3"), 2), 45) for n in ("rainy_night.1", "neon_hum.1")]
    hum = loop(hum, 0.5)
    hum = np.resize(hum, rain.shape) * 10 ** ((dsp.integrated(rain) - 7 - dsp.integrated(hum)) / 20)
    return loop(rain + hum, 2.0)


def music():
    """28 bars at 140; the last 24 repeat. The end fades into what comes just before bar 5."""
    used.add("music/fight")
    x = dsp.decode(os.path.join(RAW, "music/fight.2.mp3"), 2)[int(0.018 * SR):]  # silent until then
    bar, k = 240 / 140 * SR, int(0.05 * SR)
    i, j = int(round(4 * bar)), int(round(28 * bar))
    t = np.linspace(0, np.pi / 2, k)[:, None]
    y = x[:j].copy()
    y[-k:] = y[-k:] * np.cos(t) + x[i - k:i] * np.sin(t)
    return dsp.fades(y, 0.001, 0), i / SR


SCALE = (1174.66, 1396.91, 1567.98, 1760.0, 2093.0, 2349.32, 2793.83, 3135.96)  # D F G A C D F G: fits the music
T, S = take, strike
RECIPES = {
    "move/step_light": [lambda n=n: S("move/step_light", n, hp=120) for n in (3, 4, 7, 5)],
    "move/step_heavy": [lambda n=n: S("move/step_heavy", n) for n in (3, 5, 7, 4)],
    "move/jump": [lambda n=n: T("move/jump", n, hp=80, head=-16) for n in (3, 5, 2)],
    "move/land_light": [lambda n=n: S("move/land_light", n, hp=70, head=-5) for n in (1, 5, 6)],
    "move/land_heavy": [lambda n=n: mix((1, S("move/land_heavy", n, head=-5)), (0.6, thump(100, 45, 0.35))) for n in (5, 2, 6)],
    "move/dash": [lambda n=n: T("move/dash", n, hp=100, head=-16) for n in (5, 2, 1)],
    "move/skid": [lambda n=n: T("move/skid", n, hp=100, head=-16) for n in (5, 2, 1)],
    "move/dodge": [lambda n=n: T("move/dodge", n, hp=150, head=-18) for n in (8, 11, 7)],
    "move/cloth": [lambda n=n: T("move/cloth", n, hp=80, head=-16) for n in (3, 1, 4)],
    "swing/light": [lambda n=n: T("swing/light", n, hp=150, head=-18) for n in (2, 3, 7, 4)],
    "swing/heavy": [lambda n=n: T("swing/heavy", n, head=-16) for n in (2, 3, 7, 8)],
    "hit/light": [lambda n=n: mix((1, S("hit/light", n)), (0.35, S("hit/heavy", 6, hp=1200, max_s=0.12)), (0.3, thump(140, 60, 0.18))) for n in (3, 8, 2, 7)],
    "hit/medium": [lambda n=n, c=c: hit_medium(n, c) for n, c in ((2, 1), (3, 4), (7, 6), (4, 10))],
    "hit/heavy": [lambda n=n: hit_heavy(n) for n in (9, 3, 2, 8)],
    "hit/block": [lambda n=n: mix((1, S("hit/block", n)), (0.4, S("hit/medium", 8, max_s=0.2))) for n in (4, 3, 7)],
    "hit/launcher": [lambda n=n: launcher(n) for n in (2, 5, 6)],
    "hit/slam": [lambda n=n: mix((1, S("hit/slam", n)), (0.9, thump(85, 34, 0.8))) for n in (3, 4, 1)],
    "hit/grab": [lambda n=n, c=c: mix((1, S("hit/grab", n, hp=80, lp=9000)), (0.6, S("hit/grab", c, lp=1500))) for n, c in ((9, 1), (11, 3), (8, 4))],
    "light/pickup": [lambda f=f: chime(f) for f in SCALE],
    "light/fill": [lambda n=n, f=f: fill(n, f) for n, f in ((10, (1174.66, 1760.0)), (7, (1396.91, 2093.0)), (11, (1760.0, 2349.32)))],
    "light/full": [full],
    "light/spill": [lambda n=n: spill(n) for n in (5, 2, 1)],
    "light/clash": [clash],
    "light/charge": [lambda: charge(3, 12), lambda: charge(1, 10)],
    "big/impact": [lambda n=n: mix((1, S("big/impact", n)), (0.6, S("hit/heavy", h, hp=300)), (0.9, thump(90, 30, 1.0))) for n, h in ((5, 7), (6, 4), (2, 3))],
    "big/launch": [lambda n=n: mix((1, S("big/launch", n)), (0.4, bend(T("swing/heavy", 2, hp=80), 1.6, 0.6))) for n in (5, 2, 3)],
    "big/ko": [lambda: ko(3, 5), lambda: ko(7, 6)],
    "big/win": [lambda: mix((1, S("big/win", 6)), (0.7, S("big/impact", 2)), *[(0.12, chime(f), 0.1 * i) for i, f in enumerate((1396.91, 1760.0, 2093.0, 2793.83))])],
    "big/transform": [lambda: transform(2, 3), lambda: transform(6, 4)],
    "wight/vane_creak": [lambda n=n, r=r: T("wight/vane_creak", n, hp=70, ratio=r, lp=7000, fade=0.2) for n, r in ((5, 0.8), (4, 0.72), (3, 0.8))],
    "wight/vane_gone": [lambda n=n: T("wight/vane_gone", n, hp=200, lp=9000, ratio=0.8) for n in (2, 4, 3)],
    "wight/vane_lance": [lambda n=n, h=h: mix((1, S("wight/vane_lance", n)), (0.5, S("hit/heavy", h, hp=300, max_s=0.3)), (0.5, thump(90, 40, 0.4))) for n, h in ((3, 9), (1, 2))],
    "wight/imago_unfold": [lambda n=n: T("wight/imago_unfold", n, hp=80, ratio=0.85) for n in (5, 4)],
    "wight/imago_flutter": [lambda n=n: T("wight/imago_flutter", n, hp=90, ratio=0.85) for n in (2, 4, 5)],
    "wight/imago_shut": [lambda n=n: mix((1, S("wight/imago_shut", n, ratio=0.7)), (0.35, T("wight/imago_unfold", 4, hp=300, max_s=0.5)), (0.9, thump(85, 36, 0.5))) for n in (3, 4)],
    "wight/fray_rattle": [lambda n=n: T("wight/fray_rattle", n, hp=120, ratio=0.85) for n in (1, 3, 5)],
    "wight/fray_skitter": [lambda n=n: T("wight/fray_skitter", n, hp=150, lp=9000, ratio=0.85) for n in (6, 1, 5)],
    "wight/fray_whip": [lambda: whip(3, 1), lambda: whip(2, 3)],
    "weapon/pole_clatter": [lambda n=n: S("weapon/pole_clatter", n, ratio=0.8) for n in (5, 2, 3)],
    "weapon/scrap_creak": [lambda n=n: T("weapon/scrap_creak", n, hp=70, ratio=0.6, head=-18) for n in (3, 5, 2)],
    "ambience/rainy_night": [ambience],
    "music/fight": [music],
}
LOOPS = {"light/clash", "ambience/rainy_night", "music/fight"}
# Suggested level in play, on top of the matched files; tools/mix.py uses it.
VOLUME = {"move/step_light": -7, "move/step_heavy": -4, "move/jump": -5, "move/land_light": -6, "move/land_heavy": 0, "move/dash": -2, "move/skid": -5,
          "move/dodge": -3, "move/cloth": -10, "swing/light": -5, "swing/heavy": -2, "hit/light": -3, "hit/medium": -1, "hit/heavy": 1, "hit/block": -3,
          "hit/launcher": 0, "hit/slam": 2, "hit/grab": -3, "light/pickup": -7, "light/fill": -5, "light/full": 1, "light/spill": -5, "light/clash": -1,
          "light/charge": -2, "big/launch": -4, "big/win": -2, "wight/vane_creak": -7, "wight/vane_gone": -5, "wight/vane_lance": 0, "wight/imago_unfold": -3, "wight/imago_flutter": -5,
          "wight/imago_shut": 1, "wight/fray_rattle": -4, "wight/fray_skitter": -6, "wight/fray_whip": 0, "weapon/pole_clatter": -7, "weapon/scrap_creak": -9, "ambience/rainy_night": -10, "music/fight": -7}


def lean(x, most=0.6):
    """Turns the bass down until at most this share of the energy is below 150 Hz: small speakers have to hear the blow too."""
    for gain in range(0, -15, -1):
        y = dsp.low_shelf(x, 200, gain)
        p = np.abs(np.fft.rfft(y)) ** 2
        if p[np.fft.rfftfreq(len(y), 1 / SR) < 150].sum() <= most * p.sum():
            break
    return y


def finish(x, target):
    """Loudness match; where the peaks stand in the way they are limited, by 8 dB at most."""
    x = lean(x)
    for _ in range(3):
        x = x * 10 ** ((target - dsp.loudest(x)) / 20)
        over = dsp.true_peak(x) - CEILING
        if over > 8:
            x = x * 10 ** ((8 - over) / 20)
        if over > 0:
            x = dsp.limit(x, CEILING)
    x = x * 10 ** (-max(0, dsp.true_peak(x) - CEILING) / 20)
    return dsp.fades(x, 0.0007, 0.005)


def level_loop(y, target, start=0.0):
    i = int(start * SR)
    for _ in range(3):
        y = y * 10 ** ((target - dsp.integrated(y)) / 20)
        y = dsp.limit(np.concatenate([y, y[i:i + SR]]), CEILING)[:len(y)]
    return y


def main():
    want = sys.argv[1:] or [""]
    book = json.load(open(os.path.join(HERE, "prompts.json")))
    path = os.path.join(OUT, "manifest.json")
    sounds = json.load(open(path))["sounds"] if os.path.exists(path) else {}
    for name, makers in RECIPES.items():
        if not any(name.startswith(p) for p in want):
            continue
        for f in glob.glob(os.path.join(OUT, name + ".ogg")) + glob.glob(os.path.join(OUT, name + "_[0-9][0-9].ogg")):
            os.remove(f)
        used.clear()
        cat, files, seconds, more = name.split("/")[0], [], [], {}
        for i, make in enumerate(makers):
            x, start = make(), 0.0
            if isinstance(x, tuple):
                x, start = x
            x = level_loop(x, TARGET[cat], start) if name in LOOPS else finish(x, TARGET[cat])
            rel = name + (f"_{i + 1:02d}" if len(makers) > 1 else "") + ".ogg"
            dsp.encode(x, os.path.join(OUT, rel), 6 if name in LOOPS else 5)
            files.append("res://assets/audio/" + rel)
            seconds.append(round(len(dsp.decode(os.path.join(OUT, rel))) / SR, 4))
            if name in LOOPS:
                more = {"loop_start_s": round(start, 5), "loop_end_s": seconds[-1]}
        if name == "music/fight":
            more |= {"bpm": 140, "meter": 4, "key": "D minor (measured)"}
        if name == "light/pickup":
            more["order"] = "rising: play one after the other in a run"
        sounds[name] = {"category": cat, "use": book[name]["use"], "files": files, "seconds": seconds, "volume_db": VOLUME.get(name, 0),
                        "loop": name in LOOPS, **more, **{k: v for k, v in book[name].items() if k.startswith("prompt")}, "made_from": sorted(used)}
        print(name, *seconds)
    man = {"version": 1, "licence": "Not MIT: see LICENSE-AUDIO.md", "source": "ElevenLabs", "auditioned": False,
           "sounds": {k: sounds[k] for k in RECIPES if k in sounds}}
    with open(path, "w") as f:
        json.dump(man, f, indent=1, ensure_ascii=False)
        f.write("\n")


if __name__ == "__main__":
    main()
