#!/usr/bin/env python3
"""Measures every shipped sound and lists outliers (exit 1): level, peak, late start, slow attack, loop seam, tuning, low end.

These are measurements, not a listening test: they find a silent, clipped, late or badly looped file, not an ugly one.
"""
import json, os, sys
import numpy as np
import dsp
from dsp import SR
from build import LOOPS, OUT, ROOT, SCALE, TARGET

BLOWS = ("hit/", "big/", "move/step", "move/land", "light/pickup", "light/full", "weapon/pole")  # have to be there at once
LOW = {"hit/medium": .25, "hit/heavy": .25, "hit/slam": .25, "hit/launcher": .2, "move/land_heavy": .15, "light/full": .15, "big/impact": .3, "big/ko": .2}


def main():
    man, bad, total = json.load(open(os.path.join(OUT, "manifest.json"))), [], 0
    for name, s in man["sounds"].items():
        for i, res in enumerate(s["files"]):
            path = os.path.join(ROOT, "godot", res.removeprefix("res://"))
            total += os.path.getsize(path)
            x = dsp.decode(path, 2 if name.startswith(("music", "ambience")) else 1)
            m = x if x.ndim == 1 else x.mean(1)
            no = lambda why: bad.append(f"{os.path.basename(path)}: {why}")  # noqa: E731
            lp, goal, pk = name in LOOPS, TARGET[s["category"]], dsp.true_peak(x)
            loud = dsp.integrated(x) if lp else dsp.loudest(x)
            if not goal - (1.5 if lp else 5) <= loud <= goal + 1:
                no(f"loudness {loud:.1f}, wanted {goal}")
            if pk > -0.5:
                no(f"true peak {pk:.1f}")
            e, n = dsp.envelope(m, 1)
            e = np.sqrt(np.convolve(e ** 2, np.ones(3) / 3, "same"))
            head = np.nonzero(e > e.max() * 10 ** (-40 / 20))[0][0] * n / SR
            attack = np.nonzero(e > e.max() * 10 ** (-10 / 20))[0][0] * n / SR
            if head > .012:
                no(f"starts {head * 1000:.0f} ms late")
            if name.startswith(BLOWS) and name != "big/transform" and attack > .012:
                no(f"attack takes {attack * 1000:.0f} ms")
            p, f = np.abs(np.fft.rfft(m)) ** 2, np.fft.rfftfreq(len(m), 1 / SR)
            low = p[f < 150].sum() / p.sum()
            if low < LOW.get(name, 0):
                no(f"only {low:.0%} below 150 Hz")
            extra = ""
            if lp:
                j, w = int(s["loop_start_s"] * SR), int(.4 * SR)
                step = abs(m[-1] - m[j]) / np.percentile(np.abs(np.diff(m)), 99.9)
                change = dsp.db(np.sqrt((m[j:j + w] ** 2).mean() / (m[-w:] ** 2).mean()))
                extra = f"seam step {step:.2f}, change {change:+.1f} dB"
                if step > 1.5 or abs(change) > 3:
                    no(extra)
            if name == "light/pickup":
                hz = dsp.partials(m, 1, 500, .02, .4)[0][0]
                off = 1200 * np.log2(hz / SCALE[i])
                extra = f"{hz:.0f} Hz, {off:+.0f} cents"
                if abs(off) > 20:
                    no(extra)
            if "--table" in sys.argv:
                print(f"{os.path.relpath(path, OUT):30}{len(m) / SR:6.2f} s {loud:6.1f} LUFS {pk:5.1f} dBTP  head {head * 1000:3.0f}  attack {attack * 1000:4.0f} ms"
                      f"  <150 Hz {low:4.0%}  centroid {dsp.centroid(m):5.0f} Hz  {extra}")
    have = {os.path.join(d, f) for d, _, fs in os.walk(OUT) for f in fs if f.endswith(".ogg")}
    listed = {os.path.join(ROOT, "godot", r.removeprefix("res://")) for s in man["sounds"].values() for r in s["files"]}
    bad += [f"{f}: not in the manifest" for f in have - listed]
    print(f"{len(listed)} files, {len(man['sounds'])} sounds, {total / 1e6:.1f} MB, {len(bad)} outliers", *bad, sep="\n  ")
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
