"""The tube drawings of the four fighters. Run: python3 tools/signs/signs.py   writes godot/assets/signs/<name>.sign

A drawing is a row of lines in the order in which they light up: first the gesture, then the contour of the near side, then the far
limbs (second gas), then weapon, cloth and details. Points are given in three ways:
  limb   on an arm, a leg or the trunk: (limb, how far along in joints, angle round it: 0 front, 90 outside, 180 back, lift). With `hug`
         the point slides towards the outline as the camera sees it, so that the line stays a contour whichever way the body turns
  rest   fixed to one bone, metres in the rest pose; `flip` keeps it on the side that looks at the camera
  chain  beside a row of cloth bones
"""
import json
import os
import struct
import numpy as np

ROOT = os.path.join(os.path.dirname(__file__), '../../godot/assets')
V = lambda *a: np.array(a, float)
unit = lambda v: np.asarray(v, float) / np.linalg.norm(v)
NA = 24     # directions in the table of radii
LIMBS = dict(S=['pelvis', 'spine', 'chest', 'neck', 'head'], R=['ruparm', 'rfore', 'rhand', 'rf1a'], L=['luparm', 'lfore', 'lhand', 'lf1a'],
             P=['rthigh', 'rshin', 'rfoot', 'rtoe', 'rtoeend'], Q=['lthigh', 'lshin', 'lfoot', 'ltoe', 'ltoeend'])


class Model:
    def __init__(self, name):
        b = open(f'{ROOT}/fighters/{name}.ggf', 'rb').read()
        n = struct.unpack('<I', b[4:8])[0]
        h = json.loads(b[8:8 + n])
        self.size, self.names = h['size'], [x['name'] for x in h['bones']]
        self.rest = {x['name']: V(*x['pos']) for x in h['bones']}
        v, o = h['verts'], 8 + n

        def take(k, t):
            nonlocal o
            a = np.frombuffer(b, t, v * k, o).reshape(v, k)
            o += v * k * 4
            return a
        self.p = take(3, '<f4')
        take(3, '<f4')
        self.w, self.a0, _, _ = take(4, '<f4'), take(4, '<f4'), take(4, '<f4'), take(2, '<f4')
        self.b = take(4, '<u4')
        self.main = self.b[np.arange(v), self.w.argmax(1)]

    def basis(self, limb, i):
        J = [self.rest[n] for n in LIMBS[limb]]
        a = unit(J[i + 1] - J[i])
        e1 = V(1, 0, 0) if limb in 'SRL' or a[1] < -.7 else V(0, 1, 0)      # on a flat foot, front is up
        e2 = V(0, 1, 0) if limb in 'RL' else V(0, 0, 1)
        e1 = unit(e1 - a * (e1 @ a))
        return J[i], J[i + 1], a, e1, unit(np.cross(a, e1)) * np.sign(np.cross(a, e1) @ e2)

    def radii(self, limb, t):
        """How far the skin is from the bone at this place, in NA directions."""
        i = min(int(t), len(LIMBS[limb]) - 2)
        A, B, a, e1, e2 = self.basis(limb, i)
        bones = [self.names.index(n) for n in LIMBS[limb]] + ([self.names.index(n) for n in ('rclav', 'lclav')] if limb == 'S' else [])
        m = np.isin(self.main, bones) & (self.a0[:, 0] < 2.5)
        L = np.linalg.norm(B - A)
        d = self.p[m] - (A + (B - A) * (t - i))
        k = np.abs(d @ a) < max(.03 * self.size, .06 * L)
        d = d[k]
        x, y = d @ e1, d @ e2
        r, q = np.hypot(x, y), np.arctan2(y, x)
        out = np.full(NA, np.nan)
        for j in range(NA):
            c = 2 * np.pi * j / NA
            n = np.abs((q - c + np.pi) % (2 * np.pi) - np.pi) < .22
            if n.any():
                out[j] = np.quantile(r[n], .9)
        if np.isnan(out).all():
            out[:] = .05
        if limb != 'S':     # a slice across a bent knee meets the other half of the leg
            out = np.where(out > 1.6 * np.nanmedian(out), np.nan, out)
        ok = ~np.isnan(out)
        x = np.arange(NA)
        out = np.interp(x, np.r_[x[ok] - NA, x[ok], x[ok] + NA], np.tile(out[ok], 3))
        return out


class Sign:
    def __init__(self, name, thick):
        self.m, self.thick, self.lines = Model(name), thick * Model(name).size, []
        self.name = name

    def limb(self, l, t, phi, lift=0., hug=None):
        m = self.m
        n = LIMBS[l]
        i = min(int(t), len(n) - 2)
        f = t - i
        # near a joint the direction is shared with the neighbour
        j, w = i, 0.
        if f < .3 and i > 0:
            j, w = i - 1, .5 - f / .6
        elif f > .7 and i < len(n) - 2:
            j, w = i + 1, .5 - (1 - f) / .6
        if hug is None:
            hug = abs(np.sin(np.radians(phi))) < .72
        _, _, _, e1, e2 = m.basis(l, i)
        _, _, _, g1, g2 = m.basis(l, j)
        idx = [m.names.index(x) for x in (n[i], n[i + 1], n[j], n[j + 1])]
        r = m.radii(l, t)
        f3 = lambda v: ' '.join(f'{x:.4f}' for x in v)
        return f"L {idx[0]} {idx[1]} {f:.3f} {idx[2]} {idx[3]} {w:.3f} {np.radians(phi):.4f} {lift * m.size:.4f} {int(hug)} {f3(e1)} {f3(e2)} {f3(g1)} {f3(g2)} {f3(r)}"

    def at(self, x, y, z, bone='head', flip=1, raw=False):
        p = V(x, y, z) * (1 if raw else self.m.size)
        return f"R {self.m.names.index(bone)} {flip} {p[0]:.4f} {p[1]:.4f} {p[2]:.4f}"

    def chain(self, c, u, dx=0., dy=0., dz=0.):
        i = int(u)
        m = self.m
        last = max(int(n[len(c):]) for n in m.names if n.startswith(c) and n[len(c):].isdigit())
        i = min(i, last - 1)
        a, b = m.rest[f'{c}{i}'], m.rest[f'{c}{i + 1}']
        p = a + (b - a) * (u - i) + V(dx, dy, dz) * m.size
        return f"C {m.names.index(f'{c}{i}')} {m.names.index(f'{c}{i + 1}')} {u - i:.3f} {p[0]:.4f} {p[1]:.4f} {p[2]:.4f}"

    def arc(self, c, u, v, r, a0, a1, n, bone, flip=1):
        r = (r, r) if np.isscalar(r) else r
        return [self.at(*(V(*c) + V(*u) * r[0] * np.cos(a) + V(*v) * r[1] * np.sin(a)), bone, flip) for a in np.radians(np.linspace(a0, a1, n))]

    def line(self, name, pts, gas=1, shape='c', closed=0, thick=1., rem=0, weapon=0):
        """shape: c a curve through the points, p straight pieces with bent corners."""
        self.lines.append((f"line {name} {gas} {shape} {closed} {thick * self.thick:.4f} {rem} {weapon}", pts))

    def save(self):
        os.makedirs(f'{ROOT}/signs', exist_ok=True)
        with open(f'{ROOT}/signs/{self.name}.sign', 'w') as f:
            for h, p in self.lines:
                f.write(h + '\n' + ''.join(x + '\n' for x in p))
        print(self.name, len(self.lines), 'lines')


XYZ = np.eye(3)
X, Y, Z = XYZ


def vane():
    s = Sign('vane', .0135)
    L, H, C = s.limb, s.at, s.chain
    W = lambda x, y, z=.055, f=1: H(x, y, z, 'weapon', f)
    s.line('eye', [H(.055, 1.99, .098), H(.11, 1.975, .090), H(.165, 1.955, .062)], shape='p', rem=1)
    s.line('mark', [H(-.05, 1.665, .19, 'chest'), H(.05, 1.585, .20, 'chest'), H(-.05, 1.505, .19, 'chest')], shape='p', rem=1)
    # one stroke from the beak to the toes
    s.line('throat', [H(.275, 1.875, .0), H(.16, 1.885, .02), H(.075, 1.855, .03), L('S', 2.95, 8, .01), L('S', 2.55, 5, .012), L('S', 2.2, 0, .01), L('S', 1.75, 0), L('S', 1.1, 0), L('S', .55, 0), L('P', .12, 0), L('P', .5, 0), L('P', .92, 0)])
    s.line('crown', [H(.285, 1.90, .0), H(.17, 1.975, .02), H(.09, 2.075, .02), H(-.02, 2.115, .02), H(-.17, 2.118, .01), H(-.405, 2.085, .0), H(-.25, 2.025, .02), H(-.11, 1.955, .04)])
    s.line('shin', [L('P', 1.04, 0, .004), L('P', 1.35, 0), L('P', 1.7, 0), L('P', 2.05, 0, .005), L('P', 2.6, 20), L('P', 3.2, 40), L('P', 3.95, 30, .01)])
    s.line('back', [L('S', 2.9, 180, .01), L('S', 2.4, 180, .01), L('S', 1.8, 180), L('S', 1.0, 180), L('S', .3, 180), L('P', .15, 180), L('P', .5, 180), L('P', .85, 180)])
    s.line('arm', [L('S', 2.92, 120, .02), L('R', .02, 90, .025), L('R', .3, 180), L('R', .65, 180), L('R', .95, 180, .006)])
    s.line('calf', [L('P', 1.08, 180), L('P', 1.35, 180), L('P', 1.7, 180), L('P', 1.98, 180), H(-.085, .04, .12, 'rfoot', 0)])
    s.line('fore', [L('R', .72, 0), L('R', 1.05, 0), L('R', 1.4, 0), L('R', 1.9, 0), L('R', 2.5, 0, .01)])
    # the far side in the second gas
    s.line('leg2', [L('Q', .1, 0), L('Q', .5, 0), L('Q', .95, 0), L('Q', 1.4, 0), L('Q', 2.0, 0, .005), L('Q', 2.7, 30), L('Q', 3.9, 30, .01)], gas=2)
    s.line('arm2', [L('L', .05, 180, .01), L('L', .5, 180), L('L', 1.0, 180), L('L', 1.4, 180), L('L', 1.95, 180), L('L', 2.6, 180, .01)], gas=2)
    s.line('calf2', [L('Q', .75, 180), L('Q', 1.1, 180), L('Q', 1.4, 180), L('Q', 1.95, 180), H(-.085, .04, -.12, 'lfoot', 0)], gas=2)
    # weapon
    r = .262
    s.line('pole', [W(-.88, 0, .03, 0), W(-.4, 0, .03, 0), W(.2, 0, .03, 0), W(.74, 0, .03, 0)], shape='p', weapon=1)
    s.line('diamond', [W(1.05 - r, .0), W(1.05, -r), W(1.05 + r, 0), W(1.05, r)], shape='p', closed=1, weapon=1)
    s.line('sign', [W(.965, .125), W(1.10, 0), W(.965, -.125)], shape='p', gas=2, weapon=1, thick=1.2)
    # cloth, trims
    s.line('scarf', [C('scarf', .0, 0, .055), C('scarf', 2, 0, .075), C('scarf', 4, 0, .085), C('scarf', 6.5, 0, .085), C('scarf', 9, 0, .05), C('scarf', 12.7, 0, .0),
                     ], gas=2, thick=1.1)
    s.line('scarf2', [C('scarf', 1, 0, -.045), C('scarf', 3, 0, -.075), C('scarf', 5.5, 0, -.085), C('scarf', 8, 0, -.05), C('scarf', 10.7, 0, -.055)], gas=2)
    s.line('hem', [L('S', 1.95, 178, .006), L('S', 1.75, 130, .012, 0), L('S', 1.80, 80, .014, 0), L('S', 2.0, 30, .012, 0)], gas=2)
    s.line('boot', [L('P', 1.14, 175, .012), L('P', 1.22, 90, .012), L('P', 1.10, 5, .014)], gas=2)
    s.line('tail', [C('tail', .5, 0, .0), C('tail', 2.5, 0, .02), C('tail', 5, 0, .0), C('tail', 7.6, 0, .0)], gas=2)
    s.save()


def brunt():
    s = Sign('brunt', .0165)
    m = s.m
    L, H, C = s.limb, s.at, s.chain
    el, wr = m.rest['rfore'] / m.size, m.rest['rhand'] / m.size
    a = unit(wr - el)
    h = unit(X - a * a[0])
    pn = np.cross(h, a)
    E = lambda x, y, z, b='rhand': H(*(wr + a * x + h * y + pn * z), b, 0)
    s.line('eye', [H(.29, 1.60, .105), H(.352, 1.592, .100), H(.392, 1.588, .062), H(.40, 1.588, .012, flip=0)], shape='p', rem=1)
    s.line('ring', s.arc((.03, 1.10, .385), X, Y, .092, 100, 420, 14, 'spine'), rem=1, thick=1.1)
    s.line('hump', [H(.24, 1.675, .03), H(.12, 1.665, .03, 'neck'), L('S', 2.85, 178, .01), L('S', 2.45, 180, .01), L('S', 2.0, 180), L('S', 1.3, 180), L('S', .55, 180)])
    s.line('belly', [L('S', 2.75, 0, .01), L('S', 2.4, 0, .01), L('S', 1.9, 0), L('S', 1.3, 0), L('S', .7, 0), L('S', .15, 0), L('P', .35, 0), L('P', .85, 0)])
    # the fist: a grille of four fingers under a bar
    for i in range(4):
        y = .15 - .10 * i
        s.line(f'finger{i}', [E(.33, y, -.10), E(.40, y, -.082, f'rf{i}a'), E(.53, y, -.075, f'rf{i}a'), E(.60, y, -.062, f'rf{i}b'), E(.70, y, -.045, f'rf{i}b'), E(.715, y, .04, f'rf{i}b')], shape='p', weapon=1, thick=1.15)
    s.line('fist', [E(.02, .235, -.33), E(.355, .235, -.30), E(.355, -.235, -.30), E(.02, -.235, -.33)], shape='p', closed=1, weapon=1, thick=1.15)
    s.line('piston', [E(.19 + .10 * np.cos(q), .125 * np.sin(q), -.36) for q in np.radians(np.linspace(20, 340, 12))], gas=2, weapon=1, thick=1.1)
    s.line('arm', [L('R', .12, 180, .01), L('R', .5, 180), L('R', .95, 180), E(-.30, -.19, .0, 'rfore'), E(-.05, -.215, .0, 'rfore')])
    s.line('boot', [H(-.15, .175, .30, 'rfoot', 0), H(-.16, .025, .31, 'rfoot', 0), H(.14, .02, .33, 'rtoe', 0), H(.31, .02, .32, 'rtoe', 0), H(.31, .10, .31, 'rtoe', 0), H(.17, .15, .32, 'rtoe', 0), H(.05, .20, .31, 'rfoot', 0)], shape='p')
    s.line('thigh', [L('S', .2, 180), L('P', .3, 180), L('P', .65, 180), L('P', 1.0, 180), L('P', 1.55, 180)])
    s.line('shin', [L('P', .95, 0, .01), L('P', 1.3, 0), L('P', 1.7, 0)])
    s.line('visor', [H(.41, 1.655, .02), H(.31, 1.695, .10), H(.255, 1.60, .108), H(.30, 1.44, .10), H(.375, 1.43, .05), H(.405, 1.52, .02)], shape='p', closed=1)
    s.line('arm2', [L('L', .1, 0, .01), L('L', .5, 0), L('L', 1.0, 0), L('L', 1.5, 0), L('L', 1.95, 0), L('L', 2.7, 0, .01)], gas=2)
    s.line('leg2', [L('Q', .2, 0), L('Q', .6, 0), L('Q', .95, 0), L('Q', 1.6, 0)], gas=2)
    s.line('boot2', [H(-.15, .175, -.12, 'lfoot', 0), H(-.16, .025, -.11, 'lfoot', 0), H(.14, .02, -.10, 'ltoe', 0), H(.31, .02, -.11, 'ltoe', 0), H(.31, .10, -.12, 'ltoe', 0), H(.17, .15, -.12, 'ltoe', 0)], shape='p', gas=2)
    # exhausts, braces, tyre
    for i, (y, l) in enumerate(((.10, 0.), (-.02, -.08), (-.13, .03))):
        s.line(f'pipe{i}', [E(-.02, y, -.29), E(-.2, y * 1.05, -.25, 'rfore'), E(-.38 + l, y * 1.2, -.26, 'rfore'), E(-.54 + l, y * 1.3, -.325, 'rfore')], gas=2, weapon=1)
    s.line('brace', [L('S', 2.75, 40, .012, 0), L('S', 2.2, 28, .012, 0), L('S', 1.4, 24, .012, 0), L('S', .4, 26, .012, 0)], gas=2)
    s.line('brace2', [L('S', 2.75, -40, .012, 0), L('S', 2.2, -28, .012, 0), L('S', 1.4, -24, .012, 0), L('S', .4, -26, .012, 0)], gas=2)
    s.line('cross', [L('S', 2.65, 135, .015, 0), L('S', 2.0, 160, .015, 0), L('S', 1.2, 190, .015, 0), L('S', .4, 218, .015, 0)], gas=2)
    s.line('cross2', [L('S', 2.65, -135, .015, 0), L('S', 2.0, -160, .015, 0), L('S', 1.2, -190, .015, 0), L('S', .4, -218, .015, 0)], gas=2)
    dR = unit(V(0, -.42, .9))
    ax = unit(dR + V(0, -.5, 0))
    u = unit(np.cross(ax, X))
    s.line('tyre', s.arc(V(0, 1.42, .40) + V(-.01, .035, .015) + ax * .10, X, u * np.sign(u[1]), .235, -15, 195, 11, 'rclav', 0), gas=2)
    # what comes out of the chimney
    s.line('smoke', [H(*p, 'chest', 0) for p in ((-.365, 1.80, -.12), (-.40, 1.90, -.12), (-.33, 1.99, -.12), (-.38, 2.10, -.12), (-.51, 2.13, -.12), (-.61, 2.05, -.12), (-.58, 1.94, -.12), (-.49, 1.95, -.12), (-.48, 2.03, -.12))], gas=2)
    s.save()


def imago():
    s = Sign('imago', .0115)
    L, H, C = s.limb, s.at, s.chain
    s.line('eye', s.arc((-.075, 1.235, .222), X, Y, .034, 80, 400, 11, 'head'), rem=1)
    s.line('ring', s.arc((-.075, 1.235, .215), X, Y, .070, 100, 420, 14, 'head'), rem=1)
    s.line('hood', [H(.30, 1.165, .0), H(.17, 1.27, .03), H(.06, 1.385, .03), H(-.06, 1.405, .03), H(-.17, 1.36, .03), H(-.27, 1.235, .02), H(-.36, 1.15, .0), H(-.25, 1.09, .03), H(-.15, 1.01, .06)])
    s.line('face', [H(.30, 1.15, .02), H(.19, 1.17, .10), H(.10, 1.21, .16), H(.03, 1.12, .19), H(.06, 1.02, .15), H(.14, .985, .06)])
    s.line('front', [L('S', 2.9, 0, .012), L('S', 2.4, 0, .01), L('S', 1.6, 0), L('S', .8, 0, .01), H(.115, .60, .02, 'pelvis', 0), L('P', .55, 0), L('P', .95, 0), L('P', 1.4, 0), L('P', 1.95, 0), L('P', 2.8, 25), L('P', 3.95, 30, .01)])
    for i, c in enumerate('ab'):
        s.line('feeler' + c, [C('feeler' + c, u) for u in (.1, 1, 2, 3, 4, 5, 5.9)], gas=1 + i)
    s.line('wing', [C('wing7_', u, .012, 0, .012) for u in (.1, 1.5, 3, 4.5, 6.2)], gas=2)
    s.line('arm', [L('S', 2.8, 110, .02), L('R', .05, 90, .015), L('R', .5, 180), L('R', 1.0, 180), L('R', 1.6, 180), L('R', 2.6, 180)])
    s.line('leg', [L('P', .5, 180), L('P', 1.0, 180), L('P', 1.4, 180), L('P', 1.98, 180), H(-.05, .02, .08, 'rfoot', 0)])
    z = [('wing4_', 6.6), ('wing5_', 4.7), ('wing5_', 6.6), ('wing6_', 4.7), ('wing6_', 6.6), ('wing7_', 4.7), ('wing7_', 6.4), ('wing8_', 4.6), ('wing8_', 6.4)]
    s.line('hem', [C(c, u, -.01 if i % 2 else 0, 0, .012) for i, (c, u) in enumerate(z)], gas=2, shape='p')
    s.line('wing2', [C('wing4_', u, -.015, 0, 0) for u in (.1, 1.5, 3, 4.5, 6.2)], gas=2)
    t = np.linspace(-.25, 2.75, 9)
    rot = np.array([[np.cos(.5), -np.sin(.5)], [np.sin(.5), np.cos(.5)]])
    o = (np.c_[.275 - .205 * np.cos(t), .01 + .238 * np.sin(t)] - (.04, -.03)) @ rot.T + (.17, -.06)
    for n, b, g in (('sickle', 'weapon', 1), ('sickle2', 'weapon2', 1)):
        s.line(n, [H(-.10, 0, .024, b)] + [H(.12, .0, .024, b)] + [H(x, y, .018, b) for x, y in o], gas=g, weapon=1)
    s.line('arm2', [L('L', .05, 180, .01), L('L', .5, 180), L('L', 1.0, 180), L('L', 1.6, 180), L('L', 2.6, 180)], gas=2)
    s.line('leg2', [L('Q', .3, 0), L('Q', .95, 0), L('Q', 1.4, 0), L('Q', 1.95, 0), L('Q', 2.8, 25), L('Q', 3.95, 30, .01)], gas=2)
    s.line('seam', [C('wing6_', u, 0, 0, .012) for u in (.3, 1.5, 3, 4.4)], gas=2)
    s.line('tunic', [L('S', .1, 175, .01), H(-.05, .585, .13, 'pelvis'), H(.03, .53, .14, 'pelvis'), H(.115, .57, .06, 'pelvis')], gas=2, shape='p')
    s.save()


def fray():
    s = Sign('fray', .0125)
    L, H, C = s.limb, s.at, s.chain
    s.line('eye', [H(.165, 1.665, .078), H(.215, 1.64, .074), H(.255, 1.628, .055)], shape='p', rem=1)
    s.line('mark', [H(.045, 1.42, .16, 'chest'), H(-.035, 1.295, .165, 'chest'), H(.055, 1.285, .165, 'chest'), H(-.03, 1.15, .155, 'chest')], shape='p', rem=1, thick=1.15)
    # crest and jaw: all in one zigzag
    q = []
    B = ((.21, 1.69, .17, 100, 'head'), (.155, 1.705, .25, 114, 'head'), (.09, 1.69, .29, 128, 'head'), (.04, 1.635, .27, 143, 'neck'), (.01, 1.56, .22, 156, 'neck'), (-.05, 1.46, .17, 160, 'chest'))
    dirs = [V(np.cos(np.radians(g)), np.sin(np.radians(g))) for *_, g, _ in B]
    for i, (x, y, l, g, b) in enumerate(B):
        t = V(x, y) + dirs[i] * (l + .012)
        q.append(H(t[0], t[1], .014, b))
        if i < 5:
            v = (V(x, y) + dirs[i] * l * .33 + V(*B[i + 1][:2]) + dirs[i + 1] * B[i + 1][2] * .33) / 2
            q.append(H(v[0], v[1], .02, b))
    s.line('crest', [H(.375, 1.575, .015), H(.27, 1.66, .02)] + q, shape='p')
    s.line('front', [L('S', 3.1, 0, .012), L('S', 2.6, 0, .01), L('S', 2.0, 0), L('S', 1.2, 0), L('S', .4, 0), L('P', .15, 0), L('P', .55, 0), L('P', 1.0, 0, .008), L('P', 1.35, 0)])
    s.line('tail', [L('S', 2.6, 180, .01), L('S', 1.9, 180), L('S', .9, 180)] + [C('tail', u, 0, w) for u, w in ((1, .085), (3, .07), (5, .055), (7, .04), (9, .03), (10.8, .02))])
    s.line('hock', [L('P', .55, 180), L('P', .95, 180), L('P', 1.35, 180), L('P', 1.8, 180), H(-.205, .385, .105, 'rfoot', 0), L('P', 2.3, 180), L('P', 2.8, 180), H(-.04, .03, .11, 'rfoot', 0)], shape='c')
    s.line('jaw', [H(.38, 1.555, .02), H(.33, 1.525, .03), H(.30, 1.565, .045), H(.265, 1.52, .05), H(.235, 1.565, .06), H(.20, 1.525, .06), H(.16, 1.56, .07)], shape='p')
    s.line('arm', [L('S', 2.8, 110, .02), L('R', .05, 90, .02), L('R', .5, 180), L('R', 1.0, 180, .02), L('R', 1.5, 180), L('R', 1.95, 180), L('R', 2.8, 180, .01)])
    for i, (t, l) in enumerate(((2.45, 1.0), (2.0, .85), (1.55, .7))):
        s.line(f'rib{i}', [L('S', t, 176, .008), L('S', t - .22, 125, .012, 0), L('S', t - .28, 80, .014, 0), L('S', t - .05, 35, .012, 0)], gas=2)
    s.line('leg2', [L('Q', .15, 0), L('Q', .55, 0), L('Q', 1.0, 0, .008), L('Q', 1.4, 0), L('Q', 2.0, 0), L('Q', 2.6, 0), L('Q', 3.3, 30), L('Q', 3.95, 30, .01)], gas=2)
    s.line('claw', [L('P', 2.05, 0), L('P', 2.6, 0), L('P', 3.2, 40), L('P', 3.98, 40, .012)])
    s.line('arm2', [L('L', .05, 180, .01), L('L', .5, 180), L('L', 1.0, 180, .02), L('L', 1.5, 180), L('L', 2.0, 180), L('L', 2.9, 180, .01)], gas=2)
    s.line('chain', [C('links', u, (.034 if i % 2 else -.034), 0, .02) for i, u in enumerate(np.arange(0, 13.2, 1.0))], weapon=1, gas=2)
    w = s.m.rest['links0']
    hook = ((.02, 0), (.09, 0), (.17, .03), (.21, .10), (.17, .17), (.09, .185), (.045, .14))
    s.line('hook', [H(w[0] + q, w[1] - .085 * 14 - p, w[2] + .04, 'links13', 0) for p, q in hook], weapon=1, thick=1.3)
    s.line('coat', [C('coat0', u, -.05, 0, .02) for u in (.4, 2, 4, 6)], gas=2)
    s.line('tail2', [C('tail', u, 0, -w) for u, w in ((1.2, .08), (3, .07), (5, .055), (7, .04), (9.4, .03), (10.2, .085), (11, .02), (10.2, -.085))], gas=2)
    s.save()


if __name__ == '__main__':
    vane()
    brunt()
    imago()
    fray()
