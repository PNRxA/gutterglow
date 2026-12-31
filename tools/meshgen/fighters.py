"""The four fighters. Run: python3 tools/meshgen/fighters.py [name...]   writes godot/assets/fighters/<name>.ggf"""
import os
import sys
from meshkit import *

OUT = os.path.join(os.path.dirname(__file__), '../../godot/assets/fighters')
X, Y, Z = np.eye(3)


def sides(fn):
    """fn(side letter, sign, point mirror) for both sides."""
    r = []
    for s, g in (('r', 1), ('l', -1)):
        r += fn(s, g, lambda *a, g=g: V(a[0], a[1], a[2] * g)) or []
    return r


def rig(spine, arm_r, arm_l, leg):
    """spine: pelvis spine chest neck head points. arm: clav, shoulder, elbow, wrist, [knuckle and middle joint of four fingers], (root and
    joint of the thumb) (right side).
    leg: hip knee ankle ball toe (right side)."""
    n = ['pelvis', 'spine', 'chest', 'neck', 'head']
    j = [(a, n[i - 1] if i else None, p) for i, (a, p) in enumerate(zip(n, spine))]
    for s, arm, m in (('r', arm_r, lambda p: V(*p)), ('l', arm_l, mir)):
        par = 'chest'
        for b, p in zip(('clav', 'uparm', 'fore', 'hand'), arm):
            j.append((s + b, par, m(p)))
            par = s + b
        for i, (p, q) in enumerate(arm[4]):
            j += [(f'{s}f{i}a', s + 'hand', m(p)), (f'{s}f{i}b', f'{s}f{i}a', m(q))]
        j += [(s + 'tha', s + 'hand', m(arm[5][0])), (s + 'thb', s + 'tha', m(arm[5][1]))]
        par = 'pelvis'
        for b, p in zip(('thigh', 'shin', 'foot', 'toe', 'toeend'), leg):
            j.append((s + b, par, m(p)))
            par = s + b
    j += [('weapon', 'pelvis', V(0, 0, 0)), ('weapon2', 'pelvis', V(0, 0, 0))]
    return j


def arm_points(clav, sh, up, fo, s, d=(0, -.36, .93)):
    d = unit(d)
    el = sh + d * up
    wr = el + unit(d + V(.06, 0, 0)) * fo
    a = unit(wr - el)
    h = X - a * a[0]
    h = unit(h)
    kn = wr + a * .095 * s
    f = [(kn + h * (.036 - .024 * i) * s, kn + h * (.036 - .024 * i) * 1.03 * s + a * .05 * s) for i in range(4)]
    th = wr + a * .03 * s + h * .035 * s
    return [clav, sh, el, wr, f, (th, th + h * .045 * s + a * .035 * s)]


def hand(J, s, z, claw=0.):
    """Flesh hand of size z, half open; the pose bends the finger bones."""
    w = J[s + 'hand']
    k = (J[s + 'f1a'] + J[s + 'f2a']) / 2
    a = unit(k - w)
    h = unit(X - a * a[0])
    n = np.cross(h, a) if s == 'r' else np.cross(a, h)   # palm side
    R = np.stack([a, h, np.cross(a, h)], 1)
    B = s + 'hand'
    r = [box((w + k) / 2 + a * .004 * z, V(.055, .046, .021) * z, .016 * z, B, .02 * z, R),
         ell(w + a * .035 * z + h * .03 * z + n * .012 * z, V(.03, .022, .022) * z, B, .02 * z, R),
         cone(w - a * .05 * z, w + a * .02 * z, .032 * z, .034 * z, B, .03 * z)]
    for i in range(4):
        l = (1, 1.08, 1.02, .85)[i]
        F, T = f'{s}f{i}a', f'{s}f{i}b'
        p0, p1 = J[F], J[T]
        p2 = p1 + a * (.048 * l + claw * .05) * z + n * .006 * z
        r += [cone(p0 - a * .012 * z, p1, .0145 * z, .013 * z, F, .008 * z), cone(p1, p2, .0135 * z, (.010 - claw * .006) * z, T, .004 * z)]
    th, p = J[s + 'tha'], J[s + 'thb']
    r += [cone(th, p, .018 * z, .015 * z, s + 'tha', .012 * z), cone(p, p + a * (.04 + claw * .03) * z + h * .004 * z, .014 * z, (.011 - claw * .006) * z, s + 'thb', .008 * z)]
    return Body([Layer(r)])


def both(f, poly, x, y, body, bone, part, **kw):
    """The same decal on the right and the left flank; poly is given as seen with the fighter looking to the right."""
    if hasattr(poly, 'exterior'):    # a shape that is the same mirrored
        f.decal(poly, V(x, y, 0), X, Y, body, bone, part, **kw)
        f.decal(poly, V(x, y, 0), -X, Y, body, bone, part, **kw)
        return
    f.decal([(p[0], p[1]) for p in poly], V(x, y, 0), X, Y, body, bone, part, **kw)
    f.decal([(-p[0], p[1]) for p in poly][::-1], V(x, y, 0), -X, Y, body, bone, part, **kw)


def ring(r0, r1, n=26):
    import shapely.geometry as sg
    c = lambda r: [(r * np.cos(a), r * np.sin(a)) for a in np.linspace(0, 2 * np.pi, n, endpoint=False)]
    return sg.Polygon(c(r1), [c(r0)])


# --- Vane: a heron with a road sign -------------------------------------------------------------------------------

def vane():
    arm = arm_points(V(.01, 1.70, .045), V(0, 1.72, .185), .335, .325, 1.25)
    f = Fighter('vane', 2.16, rig([V(0, 1.17, 0), V(.01, 1.31, 0), V(.02, 1.47, 0), V(.01, 1.79, 0), V(.03, 1.88, 0)], arm, arm,
                                  [V(0, 1.14, .095), V(.03, .64, .11), V(-.03, .135, .12), V(.125, .035, .125), V(.25, .03, .125)]),
                dict(color=[.05, .85, 1.], color2=[.42, .07, 1.], heart=[.09, 1.60, 0], mark='chevron', grip=[.18, -.42]))
    J = f.pos
    P = [ell((0, 1.17, 0), V(.10, .10, .125), 'pelvis', .05), ell((-.055, 1.13, .055), V(.085, .10, .075), 'pelvis', .04),
         ell((-.055, 1.13, -.055), V(.085, .10, .075), 'pelvis', .04),
         cone((0, 1.22, 0), (.012, 1.36, 0), .088, .082, 'spine', .05, .85, X), cone((.012, 1.40, 0), (.02, 1.50, 0), .088, .112, 'chest', .05, .82, X),
         ell((.02, 1.56, 0), V(.112, .165, .152), 'chest', .05), ell((-.03, 1.60, 0), V(.09, .14, .16), 'chest', .04),
         ell((.075, 1.60, .065), V(.05, .06, .075), 'chest', .04), ell((.075, 1.60, -.065), V(.05, .06, .075), 'chest', .04),
         cone((0, 1.72, 0), (.02, 1.86, 0), .055, .05, 'neck', .05)]

    def limbs(s, g, m):
        sh, el, wr = J[s + 'uparm'], J[s + 'fore'], J[s + 'hand']
        d, e = unit(el - sh), unit(wr - el)
        h, k, a = J[s + 'thigh'], J[s + 'shin'], J[s + 'foot']
        return [cone(m(-.01, 1.73, .05), sh, .055, .062, s + 'clav', .05), ell(sh + d * .03, V(.066, .062, .075), s + 'uparm', .03),
                cone(sh, sh + d * .16, .056, .052, s + 'uparm', .03), ell(sh + d * .17 + X * .018, V(.042, .045, .085), s + 'uparm', .03, frame(Y, d)[:, [0, 1, 2]]),
                cone(sh + d * .1, el, .048, .038, s + 'uparm', .03), ell(el - X * .008, V(.04, .04, .04), s + 'fore', .02),
                cone(el, el + e * .09, .04, .049, s + 'fore', .03), cone(el + e * .09, wr, .049, .030, s + 'fore', .03),
                cone(h, h * .55 + k * .45, .092, .078, s + 'thigh', .06), cone(h * .55 + k * .45, k, .078, .054, s + 'thigh', .03),
                ell(h * .5 + k * .5 + X * .025, V(.062, .17, .06), s + 'thigh', .04), ell(k + X * .02, V(.05, .06, .048), s + 'shin', .03),
                cone(k, k * .7 + a * .3 - X * .018, .052, .060, s + 'shin', .03), cone(k * .7 + a * .3 - X * .018, a, .060, .034, s + 'shin', .03)]
    P += sides(limbs)
    # short jacket: crisp hem, sharp shoulders
    jacket = [ell((.015, 1.57, 0), V(.13, .19, .168), 'chest', .05), cone((.01, 1.42, 0), (.01, 1.55, 0), .105, .125, 'chest', .05)]
    jacket += sides(lambda s, g, m: [cone(m(0, 1.74, .06), J[s + 'uparm'] + V(-.01, .035, .03 * g), .06, .066, s + 'clav', .05),
                                     cone(J[s + 'uparm'] + V(-.01, .03, .02 * g), J[s + 'uparm'] + V(-.075, .075, .10 * g), .06, .008, s + 'clav', .03),
                                     cone(J[s + 'uparm'], J[s + 'uparm'] * .6 + J[s + 'fore'] * .4, .072, .062, s + 'uparm', .04)])
    ang = lambda q: np.arctan2(q[..., 2], q[..., 0])
    hem = lambda q: (1.455 - .05 * np.abs(((ang(q) * 7 / np.pi) % 2) - 1) + .10 * np.clip(q[..., 0] / .13, -1, 1)) - q[..., 1]
    collar = [cone((-.01, 1.74, 0), (-.035, 1.875, 0), .098, .125, 'neck', .02)]
    # hips: a slung belt; legs: tall boots with a flared top and a long toe
    belt = [cone((-.005, 1.195, .02), (.005, 1.235, -.03), .128, .122, 'pelvis', .01, .9, X)]

    def boots(s, g, m):
        k, a, b, t = J[s + 'shin'], J[s + 'foot'], J[s + 'toe'], J[s + 'toeend']
        return [cone(k * .86 + a * .14, k * .35 + a * .65, .076, .056, s + 'shin', .03), cone(k * .35 + a * .65, a, .056, .048, s + 'shin', .03),
                cone(k + V(.045, .05, 0), k * .8 + a * .2 + V(.02, 0, 0), .035, .05, s + 'shin', .03),
                ell(a + V(-.02, -.03, 0), V(.055, .07, .042), s + 'foot', .03), cone(a + V(.02, -.02, 0), b + V(0, .012, 0), .05, .04, s + 'foot', .03, .9, Y),
                cone(b + V(0, .008, 0), t, .040, .014, s + 'toe', .02), box(a + V(-.045, -.10, 0), (.026, .035, .026), .008, s + 'foot', .012)]
    straps = lambda q: -.004 * np.clip(np.cos(q[..., 1] * 95) * 3 - 2, 0, 1)
    body = Body([Layer(P), Layer(jacket, cut=hem, k=.004), Layer(collar, cut=lambda q: q[..., 1] - 1.86 - .35 * -q[..., 0], hollow=.02, k=.01), Layer(belt, cut=lambda q: np.abs(q[..., 1] - 1.215 - .25 * q[..., 2]) - .028, k=.003),
                 Layer(sides(boots), bump=straps, k=.004)])
    f.body(body, BODY, .0105, 13000)
    # head: hood swept back to a point, a beak for a mask
    hood = [ell((.02, 1.975, 0), V(.115, .125, .098), 'head', .05), cone((-.02, 1.99, 0), (-.21, 2.075, 0), .10, .035, 'head', .06),
            cone((-.21, 2.075, 0), (-.37, 2.075, 0), .035, .006, 'head', .05), cone((-.02, 1.93, 0), (-.05, 1.86, 0), .085, .085, 'head', .05)]
    mask = [ell((.055, 1.965, 0), V(.09, .10, .075), 'head', .04), cone((.085, 1.945, 0), (.255, 1.885, 0), .055, .008, 'head', .035, .7, Z)]
    head = Body([Layer(hood, cut=lambda q: q[..., 0] * .8 + (q[..., 1] - 1.97) * .35 - .072), Layer(mask, k=.003)])
    f.body(head, HEAD, .006, 2600)
    both(f, [(-.035, .006), (.0, .024), (.045, .008), (.02, -.006)], .10, 1.972, head, 'head', EYES, lift=.004, size=.012)
    ch = [(-.05, .055), (-.012, .055), (.04, 0), (-.012, -.055), (-.05, -.055), (.002, 0)]
    both(f, ch, .015, 1.585, body, None, MARK, lift=.005, size=.015, depth=.18)
    both(f, [(x * .8, y * .8) for x, y in ch], .02, .92, body, None, MARK, lift=.005, size=.015)
    for s in 'rl':
        f.body(hand(J, s, 1.25), HAND, .0052, 1300, sharp=.008, smooth=1)
    # the sign: a pole through a bent warning diamond, a lump of kerb at the other end
    f.hard(pipe([(-1.0, 0, 0), (-.4, .004, 0), (.35, -.004, 0), (.8, .012, 0), (1.18, 0, 0)], .021, 8), 'weapon', WEAPON, along=lambda v: np.clip(v[:, 0] / 1.4, -1, 1), smooth=True)
    r = np.random.RandomState(4)
    lump = trimesh.convex.convex_hull(np.array([unit(r.normal(size=3)) * V(.105, .085, .085) * r.uniform(.85, 1.1) for _ in range(26)]))
    f.hard(place(lump, (-1.0, 0, 0)), 'weapon', WEAPON, along=lambda v: v[:, 0] / 1.4)
    R = .30
    dia = [(-R, 0), (-.03, -R + .03), (.03, -R + .03), (.13, -.17), (.10, -.12), (.17, -.13), (R, -.015), (R, .02), (.02, R), (-.02, R)]

    def warp(v):
        v = v.copy()
        v[:, 2] += .55 * np.maximum(v[:, 1] - .06, 0) ** 1.3 - .35 * np.maximum(-v[:, 1] - .10, 0) + .01 * np.sin(v[:, 0] * 14)
        return v
    f.hard(place(plate(dia, .016, warp), (1.05, 0, .02)), 'weapon', WEAPON, along=lambda v: np.clip(v[:, 0] / 1.4, -1, 1))
    for z in (-1, 1):
        q = [(1.6 * x - .02, 1.6 * y) for x, y in ch]
        f.hard(place(plate(q, .006, lambda v: warp(v) + V(0, 0, .012 * z)), (1.05, 0, .02)), 'weapon', MARK, along=lambda v: np.clip(v[:, 0] / 1.4, -1, 1))
    for x in (.93, 1.14):
        f.hard(place(slab((.03, .06, .06), .008), (x, 0, 0)), 'weapon', WEAPON, along=lambda v: np.clip(v[:, 0] / 1.4, -1, 1))
    # plates on knees and forearms, two pouches, a strap
    for s, g in (('r', 1), ('l', -1)):
        k = J[s + 'shin']
        f.hard(place(plate([(-.075, -.03), (0, -.045), (.085, -.018), (.085, .018), (0, .045), (-.075, .03)], .016, lambda v: v - V(0, 0, 1) * (v[:, 1:2] ** 2 * 7), size=.03), k + V(.062, .02, 0), Y + X * .12, X), s + 'shin', GEAR)
        e, w = J[s + 'fore'], J[s + 'hand']
        d = unit(w - e)
        back = unit(V(-.25, 1, 0))
        f.hard(place(plate([(-.10, -.03), (.10, -.022), (.125, 0), (.10, .022), (-.10, .03), (-.15, 0)], .014, lambda v: v - V(0, 0, 1) * (v[:, 1:2] ** 2 * 9), size=.025), e * .42 + w * .58 + back * .05, d, back), s + 'fore', GEAR)
        f.hard(place(slab((.075, .085, .04), .01), (-.01, 1.175, .138 * g), X, V(0, 0, g)), 'pelvis', GEAR)
    # scarf: wound round the neck, two long tails
    f.hard(place(torus(.105, .045, 16, 8), (-.012, 1.80, 0), X, Y + X * .25), 'neck', CLOTH, smooth=True)
    f.chain('scarf', 'neck', [(-.09 - .115 * i, 1.81 - .035 * i, .035) for i in range(14)], stiff=.06, drag=2.2, gravity=.62, lift=.42, radius=.05)
    f.chain('tail', 'neck', [(-.09 - .105 * i, 1.79 - .05 * i, -.045) for i in range(9)], stiff=.06, drag=2.0, gravity=.66, lift=.42, radius=.05)
    wid = lambda u: .10 + .10 * np.sin(np.clip(u * 1.25, 0, 1) * np.pi * .75)
    f.ribbon('scarf', wid, lambda u: .022 - .01 * u, CLOTH, Y, strips=3, start=.68, seed=.2)
    f.ribbon('tail', lambda u: wid(u) * .8, lambda u: .02 - .01 * u, CLOTH, Y, strips=2, start=.62, seed=.7)
    return f


# --- Brunt: a hill of a man with an engine for a fist ----------------------------------------------------------------

def brunt():
    dR, dL = unit(V(0, -.42, .9)), None
    sh = V(0, 1.42, .40)
    el = sh + dR * .36
    wr = el + unit(dR + V(.05, 0, 0)) * .40
    a = unit(wr - el)
    h = unit(X - a * a[0])
    pn = np.cross(h, a)          # palm side
    kn = [wr + a * .36 + h * (.15 - .10 * i) + pn * .02 for i in range(4)]
    right = [V(0, 1.42, .12), sh, el, wr, [(p, p + a * .175 + pn * .005) for p in kn],
             (wr + a * .10 + h * .2, wr + a * .25 + h * .262 + pn * .06)]
    left = arm_points(V(0, 1.42, .12), V(0, 1.42, .37), .34, .33, 1.75)
    f = Fighter('brunt', 1.86, rig([V(-.02, .82, 0), V(0, .95, 0), V(.02, 1.13, 0), V(.13, 1.46, 0), V(.19, 1.47, 0)], right, left,
                                   [V(-.02, .79, .16), V(.03, .45, .19), V(-.03, .135, .20), V(.15, .055, .21), V(.29, .05, .21)]),
                dict(color=[1., .38, .05], color2=[1., .80, .16], heart=[.20, 1.24, 0], mark='ring', grip=[0, 0], size=1.17))
    J = f.pos
    P = [ell((-.03, .84, 0), V(.20, .16, .24), 'pelvis', .08), ell((.06, .99, 0), V(.235, .19, .26), 'spine', .10),
         ell((.03, 1.21, 0), V(.25, .24, .33), 'chest', .10), ell((-.10, 1.36, 0), V(.21, .22, .31), 'chest', .10), ell((-.12, 1.50, 0), V(.16, .14, .20), 'chest', .08),
         ell((.15, 1.27, .12), V(.12, .12, .15), 'chest', .06), ell((.15, 1.27, -.12), V(.12, .12, .15), 'chest', .06),
         cone((.02, 1.45, 0), (.17, 1.51, 0), .15, .115, 'neck', .08)]

    def limbs(s, g, m):
        sh, el, wr = J[s + 'uparm'], J[s + 'fore'], J[s + 'hand']
        d, e = unit(el - sh), unit(wr - el)
        h, k, a = J[s + 'thigh'], J[s + 'shin'], J[s + 'foot']
        big = 1.12 if s == 'r' else 1.
        return [cone(m(-.06, 1.46, .12), sh + Y * .02, .15, .15, s + 'clav', .09), ell(sh + d * .06, V(.15, .14, .16) * big, s + 'uparm', .06),
                cone(sh, el, .125 * big, .088 * big, s + 'uparm', .06), ell(sh * .45 + el * .55 + X * .05, V(.08, .085, .13), s + 'uparm', .05, frame(Y, d)),
                cone(el, el + e * .12, .09, .108, s + 'fore', .04), cone(el + e * .12, wr, .108, .072, s + 'fore', .04),
                cone(h, k, .155, .108, s + 'thigh', .09), ell(h * .5 + k * .5 + X * .04, V(.11, .15, .11), s + 'thigh', .05),
                cone(k, a, .108, .085, s + 'shin', .05)]
    P += sides(limbs)
    fold = lambda q: .0045 * np.sin(q[..., 1] * 62 + 5 * np.sin(q[..., 0] * 9 + q[..., 2] * 7)) * np.clip((.8 - q[..., 1]) * 5, 0, 1)

    def boots(s, g, m):
        k, a, b, t = J[s + 'shin'], J[s + 'foot'], J[s + 'toe'], J[s + 'toeend']
        return [cone(k * .45 + a * .55, a, .125, .105, s + 'shin', .03), ell(a + V(-.03, -.03, 0), V(.10, .09, .09), s + 'foot', .04),
                cone(a + V(.02, -.02, 0), b + V(0, .025, 0), .095, .085, s + 'foot', .04), ell(b + V(.05, .02, 0), V(.12, .08, .105), s + 'toe', .03),
                box((a + b) / 2 + V(-.05, -.085 + .015, 0), (.13, .028, .088), .01, s + 'foot', .01), box(b + V(.055, -.027, 0), (.10, .028, .095), .012, s + 'toe', .01)]
    vest = [ell((.04, 1.20, 0), V(.27, .27, .345), 'chest', .10), ell((-.10, 1.37, 0), V(.225, .235, .325), 'chest', .10), ell((.05, 1.0, 0), V(.25, .2, .275), 'spine', .08)]
    ang = lambda q: np.arctan2(q[..., 2], q[..., 0] - .0)
    tear = lambda q: (.965 + .035 * np.sin(ang(q) * 5) + .04 * np.abs(((ang(q) * 4.5) % 2) - 1)) - q[..., 1]
    openf = lambda q: np.maximum(tear(q), np.where(q[..., 0] > 0, .085 + (q[..., 1] - 1.0) * .18 - np.abs(q[..., 2] + .02), -1))
    belt = [ell((-.01, .865, 0), V(.235, .14, .268), 'pelvis', .05)]
    body = Body([Layer(P, bump=fold), Layer(vest, cut=openf, k=.005), Layer(belt, cut=lambda q: np.abs(q[..., 1] - .865) - .042, k=.004), Layer(sides(boots), k=.006)])
    f.body(body, BODY, .0125, 12500, sharp=.035, smooth=4)
    # head: small, sunk between the shoulders, a welder's shield
    hd = [ell((.255, 1.565, 0), V(.105, .115, .092), 'head', .04), ell((.27, 1.50, 0), V(.10, .07, .082), 'head', .04)]
    shield = [box((.325, 1.55, 0), (.05, .115, .088), .025, 'head', .02, frame(X - Y * .22, Z)), box((.30, 1.655, 0), (.085, .016, .098), .008, 'head', .02, frame(X - Y * .25, Z))]
    head = Body([Layer(hd), Layer(shield, k=.004)])
    f.body(head, HEAD, .007, 1700)
    both(f, [(-.028, .012), (.028, .003), (.028, -.016), (-.028, -.014)], .335, 1.585, head, 'head', EYES, lift=.004, size=.015)
    f.decal([(-.066, .013), (-.018, .004), (-.018, -.014), (-.066, -.013)], V(0, 1.578, 0), -Z, Y, head, 'head', EYES, lift=.004, size=.015)
    f.decal([(.018, .004), (.066, .013), (.066, -.013), (.018, -.014)], V(0, 1.578, 0), -Z, Y, head, 'head', EYES, lift=.004, size=.015)
    both(f, ring(.055, .085), .03, 1.10, body, None, MARK, lift=.006, size=.02, depth=.36)
    f.body(hand(J, 'l', 1.75), HAND, .008, 1500, sharp=.012, smooth=1)
    # --- the engine
    at = lambda x, y, z: wr + a * x + h * y + pn * z     # forward, thumb side, palm side
    B = 'rhand'
    g = lambda m, x, y, z, bone=B, part=SCRAP, ax=None, zz=None, **k: f.hard(place(m, at(x, y, z), a if ax is None else ax, pn if zz is None else zz), bone, part, along=lambda v: np.clip((v - el) @ a / .95, 0, 1), **k)
    # housing round the forearm
    g(rod(.125, .30, 8, .165, .012), -.33, 0, 0, 'rfore')
    g(rod(.19, .05, 8, .19, .01), -.06, 0, 0, 'rfore')
    for i in range(8):
        q = 2 * np.pi * (i + .5) / 8
        g(rod(.018, .03, 6), -.075, .155 * np.cos(q), .155 * np.sin(q), 'rfore')
    # block, with a bevelled cylinder bank on the back of the hand and cooling fins
    g(slab((.34, .40, .25), .035), .19, 0, -.035)
    g(slab((.26, .17, .14), .03), .17, .10, -.20, zz=pn + h * .5)
    g(slab((.26, .17, .14), .03), .17, -.10, -.20, zz=pn - h * .5)
    for i in range(5):
        g(slab((.014, .235, .17), .005), .07 + .05 * i, .105, -.205, zz=pn + h * .5)
        g(slab((.014, .235, .17), .005), .07 + .05 * i, -.105, -.205, zz=pn - h * .5)
    # knuckle pistons, fingers of plate
    for i in range(4):
        y = .15 - .10 * i
        g(rod(.044, .075, 8, .036, .008), .34, y, -.085)
        g(slab((.19, .088, .10), .016), .36 + .085, y, .01, f'rf{i}a')
        g(rod(.03, .094, 8), .36, y - .047, .02, f'rf{i}a', ax=h, zz=pn)
        g(slab((.16, .08, .085), .016, .12), .36 + .17 + .075, y, .015, f'rf{i}b')
        g(rod(.026, .088, 8), .36 + .175, y - .044, .025, f'rf{i}b', ax=h, zz=pn)
    g(slab((.20, .10, .11), .018, .1), .19, .235, .05, 'rtha', ax=a + h * .55)
    g(slab((.12, .085, .09), .016, .15), .30, .285, .07, 'rthb', ax=a + h * .1)
    # exhausts run back past the elbow and flare
    for y, l in ((.10, .0), (-.02, -.08), (-.13, .03)):
        path = [at(.05, y, -.24), at(-.06, y, -.245), at(-.2, y * 1.05, -.20), at(-.38 + l, y * 1.2, -.21), at(-.52 + l, y * 1.3, -.27)]
        f.hard(pipe(path, [.03, .032, .032, .034, .046], 9), 'rfore', SCRAP, smooth=True)
    f.decal(ring(.05, .078, 20), at(.19, 0, 0), a, -h, Body([Layer([box(at(.19, 0, -.035), (.17, .2, .125), .03, B, 0, np.stack([a, h, np.cross(a, h)], 1))])]), B, MARK, lift=.006)
    # a tyre on the shoulder, a stub of chimney on the back
    f.hard(place(torus(.20, .072, 24, 8, .16), sh + V(-.01, .035, .015), X, unit(dR + V(0, -.5, 0))), 'rclav', GEAR)
    f.hard(place(rod(.052, .26, 9, .058, .01), (-.24, 1.50, -.12), V(-.45, .9, -.1), Z), 'chest', GEAR)
    f.hard(place(rod(.072, .04, 9, .072, .008), (-.245, 1.51, -.12) + unit(V(-.45, .9, -.1)) * .25, V(-.45, .9, -.1), Z), 'chest', GEAR)
    f.hard(place(slab((.03, .12, .16), .012), (.245, .865, 0)), 'pelvis', GEAR)
    # loose cables at the elbow, a rag from the belt
    for i, (y, n) in enumerate(((.06, 6), (-.09, 5))):
        p = at(-.33, y, .10)
        f.chain(f'cable{i}', 'rfore', [p + V(-.03 * q, -.085 * q, .01 * q) for q in range(n)], stiff=.05, drag=.5, gravity=1., lift=0., radius=.03)
        f.ribbon(f'cable{i}', lambda u: .036, lambda u: .036, GEAR, X, cross=6, sub=2)
    f.chain('rag', 'pelvis', [(-.22 - .02 * i, .86 - .10 * i, .06) for i in range(6)], stiff=.10, drag=1.4, gravity=.9, lift=.5, radius=.06)
    f.ribbon('rag', lambda u: .26 - .07 * u, lambda u: .03 - .015 * u, CLOTH, Z + X * .6, strips=4, start=.45, seed=.4)
    # what is left of a coat, on both hips
    for i, g in enumerate((1, -1)):
        f.chain(f'flap{i}', 'pelvis', [(-.05 - .015 * q, .86 - .095 * q, (.255 + .012 * q) * g) for q in range(7)], stiff=.10, drag=1.4, gravity=.9, lift=.4, radius=.05)
        f.ribbon(f'flap{i}', lambda u: .27 - .04 * u, lambda u: .028 - .012 * u, CLOTH, X, strips=4, start=.40, seed=.5 + .2 * i)
    return f


# --- Imago: a moth in rags ----------------------------------------------------------------------------------------

def imago():
    arm = arm_points(V(0, .955, .03), V(0, .965, .115), .21, .20, 1.05)
    f = Fighter('imago', 1.42, rig([V(0, .63, 0), V(.005, .71, 0), V(.01, .80, 0), V(.01, 1.01, 0), V(.015, 1.05, 0)], arm, arm,
                                   [V(0, .61, .065), V(.025, .345, .075), V(-.02, .085, .08), V(.075, .026, .085), V(.165, .024, .085)]),
                dict(color=[1., .08, .62], color2=[.80, .005, .03], heart=[.07, .88, 0], mark='eyespot', grip=[0, 0]))
    J = f.pos
    P = [ell((-.01, .635, 0), V(.075, .075, .095), 'pelvis', .04), cone((0, .67, 0), (.01, .76, 0), .06, .058, 'spine', .04), ell((.01, .87, 0), V(.075, .115, .098), 'chest', .04),
         cone((0, .97, 0), (.01, 1.06, 0), .042, .04, 'neck', .03)]

    def limbs(s, g, m):
        sh, el, wr = J[s + 'uparm'], J[s + 'fore'], J[s + 'hand']
        h, k, a, b, t = (J[s + q] for q in ('thigh', 'shin', 'foot', 'toe', 'toeend'))
        return [cone(m(0, .965, .03), sh, .036, .044, s + 'clav', .03), cone(sh, el, .042, .029, s + 'uparm', .03), cone(el, el * .6 + wr * .4, .03, .037, s + 'fore', .02), cone(el * .6 + wr * .4, wr, .037, .024, s + 'fore', .02),
                cone(h, k, .066, .040, s + 'thigh', .04), cone(k, k * .7 + a * .3 - X * .01, .038, .042, s + 'shin', .02), cone(k * .7 + a * .3 - X * .01, a, .042, .026, s + 'shin', .02),
                cone(a + V(-.01, -.02, 0), b + V(0, .008, 0), .036, .03, s + 'foot', .02), cone(b + V(0, .006, 0), t + V(.03, .015, 0), .03, .008, s + 'toe', .015)]
    P += sides(limbs)
    wraps = lambda q: -.004 * np.clip(np.cos((q[..., 1] + .3 * q[..., 0]) * 150) * 2 - 1, 0, 1) * (q[..., 1] < .5)
    tunic = [cone((0, .88, 0), (0, .60, 0), .09, .125, 'pelvis', .03)]
    ang = lambda q: np.arctan2(q[..., 2], q[..., 0])
    body = Body([Layer(P, bump=wraps), Layer(tunic, cut=lambda q: np.maximum(.60 - .08 * np.abs(((ang(q) * 2.5) % 2) - 1) - q[..., 1], q[..., 1] - .82), hollow=.015, k=.004)])
    f.body(body, BODY, .0085, 9000, sharp=.014)
    # hood: far too large, a peak over the face, two lobes
    hood = [ell((-.02, 1.20, 0), V(.20, .185, .215), 'head', .06), cone((.05, 1.25, 0), (.27, 1.175, 0), .13, .02, 'head', .08, .75, Y),
            cone((-.12, 1.25, 0), (-.33, 1.17, 0), .13, .03, 'head', .10), ell((0, 1.10, .12), V(.13, .11, .09), 'head', .06), ell((0, 1.10, -.12), V(.13, .11, .09), 'head', .06)]
    cave = [ell((.17, 1.10, 0), V(.16, .10, .13), 'head', 0)]
    inner = Layer(cave)
    face = [ell((.03, 1.115, 0), V(.10, .105, .09), 'head', .03)]
    furr = lambda q: .012 * np.abs(np.sin(ang(q - V(0, 0, 0)) * 9 + q[..., 1] * 12)) * np.clip((1.10 - q[..., 1]) * 14, 0, 1)
    head = Body([Layer(hood, cut=lambda q: np.maximum(-inner.at(q), 1.0 + .02 * np.sin(ang(q) * 7) - q[..., 1]), bump=furr), Layer(face, k=.004)])
    f.body(head, HEAD, .0085, 4200)
    both(f, [(.03 * np.cos(t) - .004, .034 * np.sin(t)) for t in np.linspace(0, 2 * np.pi, 14, endpoint=False)], .085, 1.12, Body([Layer(face)]), 'head', EYES, lift=.012, size=.015)
    both(f, ring(.034, .062, 22), -.075, 1.235, head, 'head', MARK, lift=.005)
    for s in 'rl':
        f.body(hand(J, s, 1.05), HAND, .0048, 1000, sharp=.007, smooth=1)
    # antennae: feathered
    for s, g in (('a', 1), ('b', -1)):
        pts = [V(.06 + .10 * np.sin(t * 1.9) * .6 - .33 * t * t, 1.35 + .40 * np.sin(t * 1.75), g * (.07 + .13 * t)) for t in np.linspace(0, 1, 7)]
        f.chain('feeler' + s, 'head', pts, stiff=.55, drag=.5, gravity=.1, lift=0., radius=.0)
        teeth = lambda u: .035 + .13 * np.sin(np.pi * np.clip(u * 1.05, 0, 1)) ** .8 * (.55 + .45 * (int(round(u * 36)) % 2))
        f.ribbon('feeler' + s, teeth, lambda u: .02 - .012 * u, GEAR, X, sub=6, cross=6, seed=g * .1)
    cloak(f, 'wing', 'chest', V(-.005, .985, 0), .085, .80, 10, 8)
    # sickles
    for s, w in (('r', 'weapon'), ('l', 'weapon2')):
        f.hard(pipe([(-.13, 0, 0), (0, .004, 0), (.17, 0, 0)], [.02, .017, .018], 8), w, WEAPON, along=lambda v: np.clip(v[:, 0] / .4, 0, 1), smooth=True)
        t = np.linspace(-.25, 2.75, 16)
        o = np.c_[.27 + .0 - .23 * np.cos(t), .02 + .27 * np.sin(t)]
        i = np.c_[.285 - .175 * np.cos(t) * (1 - .02 * t), .0 + .205 * np.sin(t)]
        blade = np.concatenate([o, [[.525, .035]], i[::-1][1:]])
        rot = np.array([[np.cos(.5), -np.sin(.5)], [np.sin(.5), np.cos(.5)]])
        blade = (blade - (.04, -.03)) @ rot.T + (.17, -.06)
        f.hard(plate(blade, .014, size=.08), w, WEAPON, along=lambda v: np.clip(v[:, 0] / .4, 0, 1))
        f.hard(slab((.05, .05, .045), .01).apply_translation((.17, 0, 0)), w, WEAPON)
    return f


def cloak(f, name, parent, c, r, length, cols, rows):
    """Chains round the shoulders with a cloth hung between them. The first and last hang in front of the shoulders."""
    A = np.linspace(-2.45, 2.45, cols)        # angle from straight behind
    for i, a in enumerate(A):
        d = V(-np.cos(a), 0, np.sin(a))
        L = length * (1.05 + .22 * np.cos(a) + (.10 if i % 2 else 0))
        pts = [c + d * V(1, 1, 1.35) * (r + .20 * (j / (rows - 1)) ** 1.2) + V(0, -.02 - (L * j / (rows - 1)), 0) for j in range(rows)]
        w = unit(V(-.62 - .25 * np.cos(a), .72 * abs(np.sin(a / 1.3)) + .18, np.sin(a) * .85))
        f.chain(f'{name}{i}_', parent, pts, stiff=.10, drag=1.7, gravity=.7, lift=.5, radius=.05, wing=list(map(float, w)), sheet=name)
    su, sv = 4, 3
    whole = rows - 3      # down to here it is one piece
    nu, nv = (cols - 1) * su + 1, whole * sv + 1
    G = np.array([[f.pos[f'{name}{i}_{j}'] for j in range(rows)] for i in range(cols)])
    Pm, W, UV = [], [], []
    names = [f'{name}{i}_{j}' for i in range(cols) for j in range(rows)]
    for a in range(nu):
        x = a / su
        i = min(int(x), cols - 2)
        fx = x - i
        for b in range(nv):
            y = b / sv
            j = min(int(y), rows - 2)
            fy = y - j
            p = (G[i, j] * (1 - fx) + G[i + 1, j] * fx) * (1 - fy) + (G[i, j + 1] * (1 - fx) + G[i + 1, j + 1] * fx) * fy
            if b == nv - 1:      # ragged
                p = p + V(0, .03 * np.sin(a * 2.6) + .05 * (a % 2), 0)
            w = np.zeros(cols * rows)
            for ii, q in ((i, 1 - fx), (i + 1, fx)):
                yy = np.clip(y - .5, 0, rows - 2)
                jj = int(yy)
                fr = yy - jj
                w[ii * rows + jj] += q * (1 - fr)
                w[ii * rows + min(jj + 1, rows - 2)] += q * fr
            Pm.append(p)
            W.append(w)
            UV.append((y / (rows - 1), a / (nu - 1)))
    Pm, W, UV = np.array(Pm), np.array(W), np.array(UV)
    F = []
    for a in range(nu - 1):
        for b in range(nv - 1):
            q = a * nv + b
            F += [(q, q + nv, q + 1), (q + 1, q + nv, q + nv + 1)]
    F = np.array(F)
    m = trimesh.Trimesh(Pm, F, process=False)
    n = np.array(m.vertex_normals)
    if ((Pm - c) * V(1, 0, 1) * n).sum() < 0:
        F, n = F[:, ::-1], -n
    N = len(Pm)
    ed = np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]])
    key = {tuple(e) for e in ed}
    rim = np.array([e for e in key if (e[1], e[0]) not in key])
    F2 = np.concatenate([F, F[:, ::-1] + N, np.c_[rim[:, 1], rim[:, 0], rim[:, 0] + N], np.c_[rim[:, 1], rim[:, 0] + N, rim[:, 1] + N]])
    v = np.concatenate([Pm + n * .007, Pm - n * .007])
    f.push(v, F2, np.concatenate([n, -n]), names, np.concatenate([W, W]), CLOTH, np.r_[UV[:, 0], UV[:, 0]], np.zeros(2 * N), np.r_[np.ones(N), np.full(N, .4)], np.concatenate([UV, UV]), seed=.5)
    for i in range(cols):
        near = G[min(i + 1, cols - 1), whole] - G[max(i - 1, 0), whole]
        gap = np.linalg.norm(near) / (2 if 0 < i < cols - 1 else 1)
        f.tube(f'{name}{i}_', whole - .55, rows - 1, 9, lambda u: (near, gap * .56 * (1.02 - u) ** .75 * (1 - .3 * abs(np.sin(u * 8 + i))) + .003, .008 * (1.1 - u), 0.),
               CLOTH, .5 + .04 * i, 6, rag=lambda u: u)


# --- Fray: wire, spikes and a chain -------------------------------------------------------------------------------

def fray():
    arm = arm_points(V(.05, 1.40, .04), V(.05, 1.41, .155), .32, .34, 1.3)
    f = Fighter('fray', 1.80, rig([V(-.03, .98, 0), V(-.02, 1.09, 0), V(.01, 1.21, 0), V(.08, 1.46, 0), V(.12, 1.53, 0)], arm, arm,
                                  [V(-.02, .95, .085), V(.17, .62, .10), V(-.13, .32, .105), V(.04, .045, .11), V(.18, .035, .11)]),
                dict(color=[.68, 1., .05], color2=[.0, .75, .55], heart=[.09, 1.30, 0], mark='bolt', grip=[0, 0], digitigrade=True))
    J = f.pos
    P = [ell((-.03, .98, 0), V(.085, .085, .10), 'pelvis', .04), cone((-.03, 1.04, 0), (-.01, 1.16, 0), .062, .064, 'spine', .04), ell((.02, 1.29, 0), V(.105, .15, .125), 'chest', .05),
         ell((-.03, 1.36, 0), V(.08, .10, .12), 'chest', .04), cone((.05, 1.42, 0), (.12, 1.54, 0), .052, .046, 'neck', .04)]

    def limbs(s, g, m):
        sh, el, wr = J[s + 'uparm'], J[s + 'fore'], J[s + 'hand']
        h, k, a, b, t = (J[s + q] for q in ('thigh', 'shin', 'foot', 'toe', 'toeend'))
        return [cone(m(.03, 1.41, .04), sh, .045, .052, s + 'clav', .04), cone(sh, el, .046, .031, s + 'uparm', .03), ell(sh * .55 + el * .45 + X * .016, V(.034, .036, .07), s + 'uparm', .02, frame(Y, el - sh)),
                cone(el, el * .7 + wr * .3, .034, .043, s + 'fore', .03), cone(el * .7 + wr * .3, wr, .043, .025, s + 'fore', .03), cone(el, el - unit(wr - el) * .10 - X * .04, .025, .003, s + 'fore', .02),
                cone(h, h * .5 + k * .5, .088, .078, s + 'thigh', .05), cone(h * .5 + k * .5, k, .078, .046, s + 'thigh', .03), ell(k, V(.05, .05, .044), s + 'shin', .02),
                cone(k, k * .65 + a * .35, .048, .055, s + 'shin', .03), cone(k * .65 + a * .35, a, .055, .030, s + 'shin', .03), cone(a, a - V(.075, -.055, 0), .028, .003, s + 'foot', .02),
                cone(a, b + V(0, .01, 0), .036, .036, s + 'foot', .03), cone(b, t + V(0, .0, .035 * g), .036, .010, s + 'toe', .02), cone(b, t + V(0, 0, -.035 * g), .036, .010, s + 'toe', .02), cone(b, b + V(-.09, -.02, 0), .025, .008, s + 'foot', .02)]
    P += sides(limbs)
    ribs = lambda q: -.0045 * np.clip(np.cos((q[..., 1] - .5 * q[..., 0]) * 120) * 2 - .8, 0, 1) * ((q[..., 1] > 1.12) & (q[..., 1] < 1.36)) * (np.abs(q[..., 2]) < .14)
    waist = [cone((-.03, 1.0, 0), (-.03, 1.07, 0), .098, .078, 'pelvis', .02)]
    cuffs = sides(lambda s, g, m: [cone(J[s + 'fore'] * .45 + J[s + 'hand'] * .55, J[s + 'fore'] * .1 + J[s + 'hand'] * .9, .05, .040, s + 'fore', .02)])
    body = Body([Layer(P, bump=ribs), Layer(waist, k=.004), Layer(cuffs, k=.004)])
    f.body(body, BODY, .0092, 12000, sharp=.016)
    hd = [ell((.155, 1.625, 0), V(.10, .085, .075), 'head', .04), cone((.20, 1.61, 0), (.36, 1.555, 0), .06, .022, 'head', .04, .8, Z), cone((.15, 1.57, 0), (.31, 1.515, 0), .045, .015, 'head', .012, .8, Z),
          cone((.10, 1.66, .045), (-.02, 1.735, .10), .035, .003, 'head', .03), cone((.10, 1.66, -.045), (-.02, 1.735, -.10), .035, .003, 'head', .03)]
    head = Body([Layer(hd)])
    f.body(head, HEAD, .006, 2400)
    both(f, [(-.035, .020), (.03, .0), (.022, -.013), (-.02, -.006)], .205, 1.635, head, 'head', EYES, lift=.004, size=.012)
    bolt = [(-.03, .11), (.035, .11), (.005, .03), (.05, .03), (-.03, -.12), (-.005, -.02), (-.05, -.02)]
    both(f, bolt, .0, 1.29, body, None, MARK, lift=.005, size=.015, depth=.15)
    for s in 'rl':
        f.body(hand(J, s, 1.3, 1.), HAND, .0055, 1300, sharp=.008, smooth=1)
    # crest: blades of scrap from the brow down the neck
    for i, (x, y, l, g, b) in enumerate(((.21, 1.69, .17, 100, 'head'), (.155, 1.705, .25, 114, 'head'), (.09, 1.69, .29, 128, 'head'), (.04, 1.635, .27, 143, 'neck'), (.01, 1.56, .22, 156, 'neck'), (-.05, 1.46, .17, 160, 'chest'))):
        q = np.radians(g)
        d = V(np.cos(q), np.sin(q), 0)
        f.hard(place(plate([(-.05, -.042), (l * .55, -.03), (l, .0), (l * .4, .026), (-.05, .042)], .018, size=.2), V(x, y, 0), d, Z), b, GEAR)
    f.chain('tail', 'pelvis', [(-.10 - .10 * i, 1.0 - .055 * i + .0045 * i * i, 0) for i in range(12)], stiff=.34, drag=.5, gravity=.25, lift=0., radius=.03)
    f.ribbon('tail', lambda u: .085 * (1 - u) + .018 + (.07 * max(0, 1 - abs(u - .93) * 14)), lambda u: .075 * (1 - u) + .016, BODY, Y)
    for i, g in enumerate((1, -1)):
        f.chain(f'coat{i}', 'pelvis', [(-.07 - .05 * q, 1.03 - .10 * q, .065 * g) for q in range(7)], stiff=.08, drag=1.6, gravity=.7, lift=.6, radius=.06)
        f.ribbon(f'coat{i}', lambda u: .11 + .06 * u - .1 * max(0, u - .7), lambda u: .02 - .012 * u, CLOTH, X + Z * .4 * g, strips=3, start=.42, seed=.3 + .3 * i)
    # chain with a hook, from the right fist
    w = J['rhand'] + unit(J['rhand'] - J['rfore']) * .10
    n = 15
    f.chain('links', 'rhand', [w + V(0, -.085 * i, 0) for i in range(n)], stiff=.0, drag=.15, gravity=1., lift=0., radius=.03)
    for i in range(n - 1):
        t = torus(.03, .0115, 10, 6)
        t.vertices[:, 0] *= 1.75
        f.hard(place(t, w + V(0, -.085 * i - .042, 0), -Y, X if i % 2 else Z), f'links{i}', WEAPON, along=lambda v, i=i: np.full(len(v), i / n), smooth=True)
    hook = pipe([(0, 0, 0), (.09, 0, 0), (.17, .03, 0), (.21, .10, 0), (.17, .17, 0), (.09, .185, 0), (.045, .14, 0)], [.022, .03, .034, .034, .030, .02, .004], 8)
    f.hard(place(hook, w + V(0, -.085 * (n - 1), 0), -Y, Z), f'links{n-2}', WEAPON, along=lambda v: np.ones(len(v)))
    for s in 'r':
        for i in range(4):
            c = J['rfore'] * (.62 - .12 * i) + J['rhand'] * (.38 + .12 * i)
            f.hard(place(torus(.052, .013, 14, 5), c, X + Y * .25, J['rhand'] - J['rfore']), 'rfore', GEAR, smooth=True)
    return f


if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    for n in sys.argv[1:] or ['vane', 'brunt', 'imago', 'fray']:
        globals()[n]().save(os.path.join(OUT, n + '.ggf'))
