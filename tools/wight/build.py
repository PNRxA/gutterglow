"""What the `wight` look adds to the four fighters: python3 tools/wight/build.py [name...]
Reads godot/assets/fighters/<name>.ggf, writes godot/assets/wight/<name>.wgt (atlas, skeleton, threads) and <name>_a.webp, <name>_b.webp.

Points are strewn over the skin and joined to their neighbours. On that net:
  veins    paths of least cost from the heart to ever more points; a stretch that is already a vein is cheaper to follow, so that paths
           run together as rivers do. The union, made a tree again, with as much width as it has ends to feed.
  strokes  engraver's lines: short, evenly spaced, tapering, traced along the way from the heart; a second set across; hard edges.
Both are drawn into textures as distances, so that a shader can make them thicker or thinner.
  a: vein (1 in its middle), when the light gets there (/1.4), stroke (1 in its middle), rank of the stroke (first to last to be seen)
  b: nearness of veins, wide; share of the second colour; where a wight's skin opens; a number for each branch
Needs numpy scipy numba xatlas pillow."""
import json, os, struct, sys, time
import numpy as np
import numba as nb
import xatlas
from PIL import Image
from scipy.ndimage import distance_transform_edt
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components, dijkstra
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
SRC, OUT = (os.path.join(HERE, '../../godot/assets', d) for d in ('fighters', 'wight'))
SIZE = 1536
BODY, HEAD, HAND, CLOTH, WEAPON, SCRAP, EYES, MARK, GEAR = range(9)
unit = lambda v: v / (np.linalg.norm(v, axis=-1, keepdims=True) + 1e-9)
smooth = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))


def read(name):
    b = open(os.path.join(SRC, name + '.ggf'), 'rb').read()
    n = struct.unpack('<I', b[4:8])[0]
    h = json.loads(b[8:8 + n])
    o, v = 8 + n, h['verts']
    m = dict(h=h)
    for k, t, c in (('pos', '<f4', 3), ('nrm', '<f4', 3), ('w', '<f4', 4), ('a0', '<f4', 4), ('a1', '<f4', 4), ('uv', '<f4', 2), ('bone', '<u4', 4)):
        m[k] = np.frombuffer(b, t, v * c, o).reshape(v, c).astype('f8' if t == '<f4' else 'i8')
        o += v * c * 4
    m['f'] = np.frombuffer(b, '<u4', h['tris'] * 3, o).reshape(-1, 3).astype('i8')
    m['names'] = [x['name'] for x in h['bones']]
    m['J'] = {x['name']: np.array(x['pos']) for x in h['bones']}
    m['by'] = np.array(m['names'])[m['bone'][np.arange(v), m['w'].argmax(1)]]
    m['heart'] = np.array(h['heart']) * h['size']
    return m


def strew(m, n, rs):
    """n points over the skin, pushed apart by leaving out the crowded ones."""
    p, f = m['pos'], m['f']
    a = np.linalg.norm(np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]]), axis=1)
    N = n * 3
    t = np.searchsorted(np.cumsum(a) / a.sum(), rs.uniform(size=N)).clip(0, len(f) - 1)
    r = np.sqrt(rs.uniform(size=N))
    s = rs.uniform(size=N)
    b = np.c_[1 - r, r * (1 - s), r * s]
    q = (p[f[t]] * b[:, :, None]).sum(1)
    gap = np.sqrt(a.sum() / 2 / n) * .82
    tree = cKDTree(q)
    keep = thin(N, tree.query_pairs(gap, output_type='ndarray'))
    t, b, q = t[keep], b[keep], q[keep]
    g = lambda x: (x[f[t]] * b[:, :, None]).sum(1)
    own = f[t, b.argmax(1)]
    return dict(p=q, n=unit(g(m['nrm'])), h=(m['a1'][f[t], 2] * b).sum(1), part=m['a0'][own, 0].astype(int), own=own, by=m['by'][own], gap=gap)


@nb.njit
def leave(n, i, j):
    out = np.zeros(n, nb.boolean)
    for k in range(len(i)):
        if not out[i[k]] and not out[j[k]]:
            out[j[k]] = True
    return out


def thin(n, e):
    e = np.sort(e, 1)
    o = np.lexsort((e[:, 1], e[:, 0]))
    return ~leave(n, e[o, 0], e[o, 1])


def far(p, first, n):
    """n points, each as far as can be from those before."""
    d = np.linalg.norm(p - p[first], axis=1)
    r = []
    for _ in range(n):
        i = int(d.argmax())
        r.append(i)
        d = np.minimum(d, np.linalg.norm(p - p[i], axis=1))
    return np.array(r)


def net(s):
    k = 11
    d, j = cKDTree(s['p']).query(s['p'], k + 1)
    i = np.repeat(np.arange(len(j)), k)
    d, j = d[:, 1:].ravel(), j[:, 1:].ravel()
    ok = (d < s['gap'] * 3.2) & (np.abs(s['h'][i] - s['h'][j]) < .12) & ((s['n'][i] * s['n'][j]).sum(1) > -.3)
    i, j, d = i[ok], j[ok], d[ok]
    e = np.unique(np.sort(np.c_[i, j], 1), axis=0)
    # pieces that touch nothing are tied on where they come nearest
    n = len(s['p'])
    extra = []
    while True:
        c = connected_components(coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), (n, n)), directed=False)[1]
        main = c == np.bincount(c).argmax()
        if main.all():
            break
        inn, out = np.where(main)[0], np.where(~main)[0]
        q, k = cKDTree(s['p'][inn]).query(s['p'][out])
        first = {}
        for x in np.argsort(q):
            first.setdefault(c[out[x]], (inn[k[x]], out[x]))
        extra = np.array(list(first.values()))
        e = np.concatenate([e, np.sort(extra, 1)])
    return e, np.linalg.norm(s['p'][e[:, 0]] - s['p'][e[:, 1]], axis=1)


def veins(m, s, e, w, rs):
    n = len(s['p'])
    rough = (rs.uniform(size=n) ** 3) * 5 + 1.6 * np.abs(np.sin(s['p'] @ rs.normal(size=3) * 60 + 3 * np.sin(s['p'] @ rs.normal(size=3) * 38)))
    ink = np.isin(s['part'], (EYES, HEAD))
    cost = w * (1 + rough[e].mean(1)) + 1e-6
    front = np.where(np.isin(s['by'], ['chest', 'spine']) & (s['part'] != GEAR))[0]
    # the heart shows on both flanks: the root is tied to the nearest skin right, left and in front
    c = m['heart']
    roots = [front[np.linalg.norm(s['p'][front] - (c + np.array(o) * m['h']['size']), axis=1).argmin()] for o in ((0, 0, .5), (0, 0, -.5), (.5, 0, 0))]
    E = np.concatenate([e, [(r, n) for r in roots]])
    W = np.r_[cost, np.full(len(roots), .001)]
    used = np.zeros(len(E), bool)
    used[-len(roots):] = True
    key = {(a, b): i for i, (a, b) in enumerate(map(tuple, E))}
    goals = far(s['p'], roots[0], 1700)
    goals = goals[~(ink[goals] & (rs.uniform(size=len(goals)) < .8))]
    big = np.sqrt(len(goals) / 1700)
    for k in (9, 20, 45, 100, 240, 600, 1700):
        q = np.where(used, W * .32, W)
        _, pre = dijkstra(coo_matrix((q, (E[:, 0], E[:, 1])), (n + 1, n + 1)).tocsr(), directed=False, indices=n, return_predecessors=True)
        for g in goals[:k]:
            while g != n:
                o = pre[g]
                i = key[(min(g, o), max(g, o))]
                g = o
                if used[i]:
                    pass
                used[i] = True
    i = np.where(used)[0]
    d, pre = dijkstra(coo_matrix((W[i], (E[i, 0], E[i, 1])), (n + 1, n + 1)).tocsr(), directed=False, indices=n, return_predecessors=True)
    on = np.where(np.isfinite(d))[0]
    order = on[np.argsort(d[on])]
    ends = np.zeros(n + 1)
    kids = np.zeros(n + 1, int)
    for g in order[::-1]:
        if g != n:
            if kids[g] == 0:
                ends[g] = 1
            ends[pre[g]] += ends[g]
            kids[pre[g]] += 1
    r = (.0011 + .00125 * ends ** .42) * (.8 + .2 * m['h']['height'] / 2)
    r = np.minimum(r, .0125)
    # when the light arrives: as the way over the skin says, a little ahead or late, never before the stretch behind it
    late = np.zeros(n + 1)
    t = np.zeros(n + 1)
    tone = np.zeros(n + 1)
    H = np.r_[s['h'], 0]
    for g in order:
        o = pre[g]
        if g == n:
            continue
        late[g] = late[o] * .97 + (rs.normal() * .05 if kids[o] > 1 else 0)
        tone[g] = rs.uniform() if kids[o] > 1 and ends[g] < .5 * ends[o] else tone[o]
        t[g] = max(t[o] + 1e-4, H[g] * .97 + np.clip(late[g], -.09, .09) * smooth(.1, .3, H[g]))
    # straighten the zigzag of the net, keep the kinks
    P = np.r_[s['p'], [c]]
    Q = P.copy()
    seg = np.array([(pre[g], g) for g in order if g != n and pre[g] != n])
    for _ in range(3):
        a, k = np.zeros_like(Q), np.zeros(n + 1)
        for x, y in ((0, 1), (1, 0)):
            np.add.at(a, seg[:, x], Q[seg[:, y]])
            np.add.at(k, seg[:, x], 1)
        q = k > 1
        Q[q] = Q[q] * .5 + a[q] / k[q, None] * .5
    # dense points along every stretch
    L = np.linalg.norm(Q[seg[:, 0]] - Q[seg[:, 1]], axis=1)
    c = np.maximum(2, np.ceil(L / .0012)).astype(int)
    i = np.repeat(np.arange(len(seg)), c)
    u = (np.arange(len(i)) - np.repeat(np.cumsum(c) - c, c)) / np.repeat(c, c)
    a, b = seg[i, 0], seg[i, 1]
    mix = lambda x: x[a] * (1 - u) + x[b] * u
    pts = dict(p=Q[a] * (1 - u)[:, None] + Q[b] * u[:, None], r=mix(r), t=mix(t), tone=tone[b])
    # threads: the longest ways from an end to a stretch already taken
    taken = np.zeros(n + 1, bool)
    threads = []
    tree = cKDTree(m['pos'])
    for g in order[::-1]:
        if kids[g] or g == n:
            continue
        path = []
        while g != n and not taken[g]:
            path.append(g)
            taken[g] = True
            g = pre[g]
        if g != n:
            path.append(g)
        if len(path) > 1:
            l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P[path], axis=0), axis=1))]
            if l[-1] > .10:
                k = max(4, int(l[-1] / .035))
                x = np.array(path)[::-1][np.searchsorted(l, np.linspace(0, l[-1], k)).clip(0, len(path) - 1)]
                v = tree.query(P[x])[1]
                threads.append((l[-1], v[np.r_[True, np.diff(v) != 0]]))
    threads = [t[1] for t in sorted(threads, key=lambda t: -t[0])[:260] if len(t[1]) > 2]
    print('  veins', len(seg), 'stretches', len(threads), 'threads')
    return pts, threads


@nb.njit
def trace(p, n, D, off, nxt, seeds, step, gap, longest, least, taken, mine0):
    """Strokes along D, both ways from each seed, until they come near another."""
    out_p, out_u, out_k = [], [], []
    N = len(p)
    k = 0
    mine = np.full(N, -1, nb.int64) if mine0 is None else mine0
    for s in seeds:
        if taken[s]:
            continue
        ways = []
        total = 0
        want = longest * (.35 + .65 * np.random.random())
        for sg in (1., -1.):
            q, x, l = p[s].copy(), s, 0.
            way = [q.copy()]
            old = D[s] * sg
            while l < want / 2:
                d = D[x] * sg
                if d[0] * old[0] + d[1] * old[1] + d[2] * old[2] < .5:
                    break
                old = d
                q = q + d * step
                best, bi = 1e9, x
                for it in range(2):
                    c = bi
                    for j in range(off[c], off[c + 1]):
                        y = nxt[j]
                        e = ((p[y] - q) ** 2).sum()
                        if e < best:
                            best, bi = e, y
                if best > (gap * 2.) ** 2:
                    break
                x = bi
                q = q - n[x] * ((q - p[x]) * n[x]).sum()
                if taken[x] and mine[x] != k:
                    break
                way.append(q.copy())
                l += step
            ways.append(way)
            total += len(way)
        if total * step < least:
            continue
        a = ways[1][::-1] + ways[0][1:]
        for i in range(len(a)):
            out_p.append(a[i])
            out_u.append((i + .5) / len(a))
            out_k.append(k)
        # everything near is taken
        x = s
        for q in a:
            best, bi = 1e9, x
            for it in range(3):
                c = bi
                for j in range(off[c], off[c + 1]):
                    y = nxt[j]
                    e = ((p[y] - q) ** 2).sum()
                    if e < best:
                        best, bi = e, y
            x = bi
            for j in range(off[x], off[x + 1]):
                y = nxt[j]
                if ((p[y] - q) ** 2).sum() < gap * gap:
                    taken[y] = True
                    mine[y] = k
            taken[x] = True
            mine[x] = k
        k += 1
    P = np.zeros((len(out_p), 3))
    for i in range(len(out_p)):
        P[i] = out_p[i]
    return P, np.array(out_u), np.array(out_k), k


def strokes(m, s, e, w, rs):
    n = len(s['p'])
    i, j = np.r_[e[:, 0], e[:, 1]], np.r_[e[:, 1], e[:, 0]]
    o = np.argsort(i, kind='stable')
    i, j = i[o], j[o]
    off = np.searchsorted(i, np.arange(n + 1))
    # which way the light runs, and how the skin bends, by least squares over the neighbours
    d = s['p'][j] - s['p'][i]
    A = np.zeros((n, 3, 3))
    np.add.at(A, i, d[:, :, None] * d[:, None, :])
    A += np.eye(3) * 1e-7 + s['n'][:, :, None] * s['n'][:, None, :] * 1e-3
    b = np.zeros((n, 3))
    np.add.at(b, i, d * (s['h'][j] - s['h'][i])[:, None])
    D = np.linalg.solve(A, b[:, :, None])[:, :, 0]
    D = unit(D - s['n'] * (D * s['n']).sum(1)[:, None])
    for _ in range(14):
        a = D.copy()
        np.add.at(a, i, D[j] * .6)
        D = unit(a - s['n'] * (a * s['n']).sum(1)[:, None])
    bend = np.zeros(n)
    np.add.at(bend, i, -((s['n'][i] * d).sum(1)) / (np.linalg.norm(d, axis=1) ** 2 + 1e-9))
    bend /= np.maximum(np.diff(off), 1)
    for _ in range(3):
        a = bend.copy()
        np.add.at(a, i, bend[j])
        bend = a / (np.diff(off) + 1)
    k = m['h']['height'] / 2
    R = []
    rank0 = 0
    step = .004
    # along: first where the skin bends out most, so that ridges get a line
    for dirs, gap, longest, least, share in ((D, .0085 * k, .30 * k, .02, 0.), (np.cross(s['n'], D), .0085 * k, .10 * k, .015, .5)):
        ok = np.isin(s['part'], (BODY, HEAD, HAND, CLOTH, WEAPON, SCRAP, GEAR)) if share == 0 else np.isin(s['part'], (BODY, HEAD, HAND))
        # across: only on bent, bare flesh
        ok &= True if share == 0 else (np.sin(s['p'] @ np.array([21., 13, 9]) / k) + .5 * np.sin(s['p'] @ np.array([-31., 23, 19]) / k) > .35)
        score = bend * .02 + rs.uniform(size=n) * .35
        seeds = np.argsort(-score)
        seeds = seeds[ok[seeds]]
        P, u, q, c = trace(s['p'], s['n'], dirs, off, j, seeds, step, max(gap, s['gap'] * 1.2), longest, least, ~ok, None)
        rank = rs.uniform(size=c)
        R.append((P, .0021 * k * np.sin(np.clip(u, .02, .98) * np.pi) ** .6, np.clip(share + (1 - share) * rank[q], 0, 1)))
        print('  strokes', c)
    # hard edges and the rims of plates
    p, f = m['pos'], m['f']
    hard = np.isin(m['a0'][f[:, 0], 0], (WEAPON, SCRAP, GEAR))
    f = f[hard]
    _, same = np.unique(np.round(p, 5), axis=0, return_inverse=True)
    fn = unit(np.cross(p[f[:, 1]] - p[f[:, 0]], p[f[:, 2]] - p[f[:, 0]]))
    ed = np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]])
    of = np.tile(np.arange(len(f)), 3)
    kk = np.sort(same.ravel()[ed], 1)
    o = np.lexsort((kk[:, 1], kk[:, 0]))
    kk, ed, of = kk[o], ed[o], of[o]
    q = np.where((kk[1:] == kk[:-1]).all(1))[0]
    q = q[(fn[of[q]] * fn[of[q + 1]]).sum(1) < .82]
    a, b = p[ed[q, 0]], p[ed[q, 1]]
    if len(a):
        c = np.maximum(2, np.linalg.norm(b - a, axis=1) / .0015).astype(int)
        x = np.repeat(np.arange(len(a)), c)
        u = (np.arange(len(x)) - np.repeat(np.cumsum(c) - c, c)) / np.repeat(c - 1, c)
        R.append((a[x] * (1 - u)[:, None] + b[x] * u[:, None], np.full(len(x), .0022 * k), np.full(len(x), .04)))
    return [np.concatenate(x) for x in zip(*R)]


@nb.njit
def raster(uv, f, size, own, bary):
    for t in range(len(f)):
        a, b, c = uv[f[t, 0]], uv[f[t, 1]], uv[f[t, 2]]
        den = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if abs(den) < 1e-12:
            continue
        x0, x1 = int(max(0, min(a[0], b[0], c[0]) - 1)), int(min(size - 1, max(a[0], b[0], c[0]) + 1))
        y0, y1 = int(max(0, min(a[1], b[1], c[1]) - 1)), int(min(size - 1, max(a[1], b[1], c[1]) + 1))
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                px, py = x + .5, y + .5
                v = ((px - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (py - a[1])) / den
                w = ((b[0] - a[0]) * (py - a[1]) - (px - a[0]) * (b[1] - a[1])) / den
                u = 1 - v - w
                least = min(u, v, w)
                if least >= -1e-6 or (own[y, x] < 0 and least > -.35):
                    own[y, x] = t
                    bary[y, x, 0], bary[y, x, 1], bary[y, x, 2] = u, v, w


def share(m, pos, by, h, part):
    """How much of the second colour: chest and ends in the first, a belt between them and the cloth in the second."""
    k = m['h']['size']
    w = .16 * (np.sin(pos @ np.array([5., 3.4, 4.1]) / k + 1) + np.sin(pos @ np.array([-7.3, 6.1, 5.2]) / k))
    x = h + w * .55
    body = smooth(.20, .34, x) * (1 - smooth(.52, .72, x))
    cloth = 1 - smooth(.62, .98, x + w)
    return np.where(part == CLOTH, cloth, body)


# --- the skeleton ---------------------------------------------------------------------------------------------------------------

class Bones:
    def __init__(self, m):
        self.m, self.v, self.n, self.b, self.w, self.f, self.h, self.c = m, [], [], [], [], [], [], 0

    def tube(self, path, r, bone, cross=7, flat=None, kind=0.):
        """bone: a name or, for each point, a list of (name, weight). r: number or list. kind 0 ribs and spine, 1 limbs."""
        path = np.asarray(path, float)
        n = len(path)
        r = np.broadcast_to(r, n)
        ref = unit(np.array([.31, .52, .8]))
        t = unit(np.gradient(path, axis=0))
        for i in range(n):
            a = unit(np.cross(t[i], ref))
            o = np.cross(t[i], a)
            q = [(bone, 1.)] if isinstance(bone, str) else bone[i]
            ids = [self.m['names'].index(x) for x, _ in q] + [0] * (4 - len(q))
            ws = [x for _, x in q] + [0.] * (4 - len(q))
            for j in range(cross):
                g = 2 * np.pi * j / cross
                d = a * np.cos(g) + o * np.sin(g)
                k = 1 if flat is None else np.sqrt(((d * flat) ** 2).sum())
                self.v.append(path[i] + d * r[i] * k)
                self.n.append(d)
                self.b.append(ids)
                self.w.append(ws)
                self.h.append((kind, i / (n - 1), 0, 0))
        for i in range(n - 1):
            for j in range(cross):
                a, b = self.c + i * cross + j, self.c + i * cross + (j + 1) % cross
                self.f += [(a, b, a + cross), (b, b + cross, a + cross)]
        self.c += n * cross

    def shaft(self, a, b, r, bone, knob=1.7, bow=None, kind=1.):
        u = np.linspace(0, 1, 11)
        p = a + (b - a) * u[:, None]
        if bow is not None:
            p = p + np.sin(u * np.pi)[:, None] * bow
        x = np.minimum(u, 1 - u)
        q = r * (1 + (knob - 1) * np.exp(-(x / .10) ** 2)) * np.where(x == 0, .55, 1)
        self.tube(p, q, bone, kind=kind)


def skeleton(m, s):
    J, B = m['J'], Bones(m)
    k = m['h']['height'] / 2
    X, Y, Z = np.eye(3)
    wide = np.linalg.norm(J['ruparm'] - J['luparm']) / .37    # Vane 1
    R = .0125 * k * wide ** .5
    # spine from hips to skull, a little behind the middle
    P = [J['pelvis'], J['spine'], J['chest'], J['neck'], J['head']]
    N = ['pelvis', 'spine', 'chest', 'neck', 'head']
    trunk = s['p'][np.isin(s['by'], ['pelvis', 'spine', 'chest', 'rclav', 'lclav']) & np.isin(s['part'], (BODY,))]

    def back(y, z=0):
        q = trunk[(np.abs(trunk[:, 1] - y) < .04 * k) & (np.abs(trunk[:, 2]) < .05 * k * wide)]
        return q[:, 0].min() if len(q) else J['chest'][0] - .1 * k
    L = np.r_[0, np.cumsum([np.linalg.norm(b - a) for a, b in zip(P, P[1:])])]
    count = 17
    line, who = [], []
    for u in np.linspace(0, L[-1] * .97, count):
        i = min(np.searchsorted(L, u, side='right') - 1, 3)
        f = (u - L[i]) / (L[i + 1] - L[i])
        p = P[i] * (1 - f) + P[i + 1] * f
        if i < 3:
            p = p * .45 + np.array([back(p[1]) + .035 * k, p[1], 0]) * .55
        line.append(p)
        who.append([(N[i], 1 - smooth(.5, 1.0, f) * .5), (N[i + 1], smooth(.5, 1., f) * .5)])
    line = np.array(line)
    for _ in range(2):
        line[1:-1] = line[1:-1] * .5 + (line[:-2] + line[2:]) * .25
    T = unit(np.gradient(line, axis=0))
    for i, p in enumerate(line):
        g = .9 - .35 * i / count
        l = .5 * np.linalg.norm(line[min(i + 1, count - 1)] - line[max(i - 1, 0)]) / (2 if 0 < i < count - 1 else 1)
        B.tube([p - T[i] * l * .8, p - T[i] * l * .7, p, p + T[i] * l * .7, p + T[i] * l * .8], np.array([.5, 1.5, 1.05, 1.5, .5]) * R * 1.25 * g, [who[i]] * 5, 8)
        b = unit(np.cross(T[i], Z)) * -1
        b = b if b[0] < 0 else -b
        B.tube([p, p + b * R * 1.8 * g - T[i] * R, p + b * R * 3.6 * g - T[i] * R * 2.2], np.array([1., .8, .15]) * R * g, [who[i]] * 3, 6, kind=.5)
        for z in (-1, 1):
            B.tube([p, p + Z * z * R * 3 * g + b * R], [R * .8 * g, R * .3 * g], [who[i]] * 2, 5, kind=.5)
    # ribs: from the spine round to the breastbone, lower in front, just under the skin
    ch0, ch1 = J['spine'][1] * .45 + J['chest'][1] * .55, J['ruparm'][1] + .01 * k
    ax = lambda y: np.array([np.interp(y, line[:, 1], line[:, 0]), y, 0]) * .5 + np.array([np.interp(y, [p[1] for p in P[:4]], [p[0] for p in P[:4]]), y, 0]) * .5

    def skin(y, g):
        """from the axis outwards at angle g (0 forward, pi back) to the skin"""
        c = ax(y)
        d = np.array([np.cos(g), 0, np.sin(g)])
        q = trunk - c
        q = q[(np.abs(q[:, 1]) < .035 * k)]
        a = q @ d
        off = np.linalg.norm(q[:, [0, 2]] - a[:, None] * d[[0, 2]], axis=1)
        a = a[(off < .035 * k) & (a > 0)]
        return np.percentile(a, 60) if len(a) > 2 else np.nan
    pairs = 9
    for side in (1, -1):
        for i in range(pairs):
            u = i / (pairs - 1)
            y0 = ch0 + (ch1 - ch0) * u
            G = np.linspace(np.pi * .97, .30 + (.75 * (1 - u) ** 3 if u < .4 else .0), 20)
            drop = (.055 + .06 * np.sin(u * np.pi)) * k * wide ** .6
            Y0 = y0 - drop * smooth(np.pi, .2, G) + .012 * k
            rr = np.array([skin(y, g * side) for y, g in zip(Y0, G)])
            ok = ~np.isnan(rr)
            if ok.sum() < 4:
                continue
            rr = np.interp(np.arange(20), np.where(ok)[0], rr[ok])
            rr = np.minimum(rr, np.median(rr) * 1.35)
            for _ in range(5):
                rr[1:-1] = rr[1:-1] * .4 + (rr[:-2] + rr[2:]) * .3
            p = np.array([ax(y) + (r * .90 + .0) * np.array([np.cos(g), 0, np.sin(g) * side]) for y, g, r in zip(Y0, G, rr)])
            j = np.argmin(np.abs(line[:, 1] - y0))
            p[0] = line[j]
            p[1] = p[1] * .6 + line[j] * .4
            a = np.linspace(0, 1, 20)
            low = 1 - smooth(J['spine'][1], J['chest'][1] + .02, np.array([y0]))[0]
            B.tube(p, R * (1.0 - .45 * a) * (1 - smooth(.93, 1, a) * .8), [[('chest', 1 - low * .6), ('spine', low * .6)]] * 20, 7)
    # breastbone, collarbones, shoulder blades, hips
    top, bot = ax(ch1 - .03 * k), ax(ch0 + (ch1 - ch0) * .45)
    st = [p + X * (np.nan_to_num(skin(p[1], 0.), nan=.1 * k) * .9) for p in (bot, (top + bot) / 2, top)]
    B.tube(st, np.array([.5, 1.3, 1.5]) * R, 'chest', 6)
    for z, a in ((1, 'r'), (-1, 'l')):
        cl, sh = J[a + 'clav'], J[a + 'uparm']
        B.shaft(st[2] + Z * z * R, sh + Y * .02 * k, R * .8, a + 'clav', 1.4, X * .02 * k + Y * .015 * k)
        bx = back(sh[1] - .08 * k)
        c = np.array([bx + .03 * k, sh[1] - .08 * k, (cl[2] + sh[2]) / 2 * .95])
        B.tube([sh, c + Y * .06 * k + Z * z * .02 * k, c - Y * .10 * k - Z * z * .02 * k, c + Y * .02 * k - Z * z * .05 * k, sh], np.array([.9, .6, .6, .5, .7]) * R, a + 'clav', 5)
        g = np.linspace(-.9, 3.6, 12)
        h = J['pelvis'] * .4 + J[a + 'thigh'] * .6
        rx, rz = .075 * k * wide ** .5, .05 * k * wide ** .7
        B.tube([h + np.array([np.cos(t) * rx, .02 * k + np.sin(t) * rx * .95, z * rz * (.5 + .5 * np.sin(t))]) for t in g], R * 1.05, 'pelvis', 6)
        # arm
        el, wr = J[a + 'fore'], J[a + 'hand']
        th = np.linalg.norm(m['pos'][m['by'] == a + 'uparm'] - (sh + el) / 2, axis=1)
        B.shaft(sh, el, R * 1.15, a + 'uparm')
        d = unit(np.cross(wr - el, X)) * R * 1.25
        B.shaft(el - d * .6, wr - d, R * .75, a + 'fore', 1.6, -d * .8)
        B.shaft(el + d * .9 - (wr - el) * .06, wr + d, R * .72, a + 'fore', 1.6, d * .8)
        for f in ('f0', 'f1', 'f2', 'f3', 'th'):
            p, q = J[f'{a}{f}a'], J[f'{a}{f}b']
            own = m['pos'][m['by'] == f'{a}{f}b']
            tip = own[((own - q) @ unit(wr - el)).argmax()] if len(own) else q + (q - p)
            rr = R * .55 * (np.linalg.norm(q - p) / (.06 * k)) ** .6
            B.shaft(wr, p, rr, a + 'hand', 1.5)
            B.shaft(p, q, rr, f'{a}{f}a', 1.6)
            B.tube([q, q * .85 + tip * .15, q * .4 + tip * .6, tip], np.array([1.5, .95, .7, .1]) * rr, f'{a}{f}b', 6, kind=1.)
        # leg
        hp, kn, an, to, te = (J[a + x] for x in ('thigh', 'shin', 'foot', 'toe', 'toeend'))
        B.shaft(hp, kn, R * 1.4, a + 'thigh', 1.6)
        B.shaft(kn, an, R * 1.1, a + 'shin', 1.6)
        d = unit(np.cross(an - kn, Z)) * R * 1.8
        B.shaft(kn + d * .7, an + d * .6, R * .55, a + 'shin', 1.4)
        for q in (-1, 0, 1):
            B.shaft(an, to + Z * q * .022 * k * wide ** .5, R * .55, a + 'foot', 1.4)
            B.tube([to + Z * q * .022 * k * wide ** .5, te + Z * q * .025 * k * wide ** .5], [R * .6, R * .25], a + 'toe', 5, kind=1.)
    return B


# --------------------------------------------------------------------------------------------------------------------------------

def build(name):
    t0 = time.time()
    m = read(name)
    rs = np.random.RandomState(sum(map(ord, name)))
    s = strew(m, 110000, rs)
    e, w = net(s)
    print(name, len(s['p']), 'points, gap', round(s['gap'] * 1000, 1), 'mm')
    V, threads = veins(m, s, e, w, rs)
    S = strokes(m, s, e, w, rs)
    print('  ', round(time.time() - t0), 's')
    at = xatlas.Atlas()
    at.add_mesh(m['pos'].astype('f4'), m['f'].astype('u4'), m['nrm'].astype('f4'))
    co, po = xatlas.ChartOptions(), xatlas.PackOptions()
    co.max_iterations = 2
    po.resolution, po.padding, po.bilinear = SIZE, 3, True
    at.generate(co, po)
    vmap, fi, uv = at[0]
    uv = uv.astype('f8')
    print('   atlas', at.width, at.height, 'charts', at.chart_count, 'filled', round(at.utilization, 2), round(time.time() - t0), 's')
    own, bary = np.full((SIZE, SIZE), -1), np.zeros((SIZE, SIZE, 3))
    px = uv * np.array([at.width, at.height]) * min(1, SIZE / max(at.width, at.height))
    raster(px, fi.astype('i8'), SIZE, own, bary)
    yy, xx = np.where(own >= 0)
    vi = vmap[fi[own[yy, xx]]].astype('i8')
    ba = np.clip(bary[yy, xx], -.3, 1.3)
    g = lambda x: (x[vi] * (ba[:, :, None] if x.ndim > 1 else ba)).sum(1)
    P = g(m['pos'])
    h, part = g(m['a1'][:, 2]), m['a0'][vi[:, 0], 0]
    by = m['by'][vi[:, 0]]
    A, B = np.zeros((SIZE, SIZE, 4)), np.zeros((SIZE, SIZE, 4))
    # veins: best of three sizes, so that a thick one is not lost behind a thin one that is nearer
    core, when, tone, near = np.zeros(len(P)), h.copy(), np.zeros(len(P)), np.zeros(len(P))
    for lo, hi in ((0, .0032), (.0032, .0055), (.0055, 1)):
        q = np.where((V['r'] >= lo) & (V['r'] < hi))[0]
        if not len(q):
            continue
        d, i = cKDTree(V['p'][q]).query(P, workers=-1)
        r, i = V['r'][q[i]], q[i]
        # small ones never get to white: the pattern keeps an order from far away
        c = np.clip(1 - d / (r * 3 + .002), 0, 1) * (.62 + .38 * smooth(.0025, .0065, r))
        x = c > core
        core[x], when[x], tone[x] = c[x], V['t'][i[x]], V['tone'][i[x]]
        near = np.maximum(near, np.exp(-d / (r * 4 + .004)) * np.clip(.35 + r / .006, 0, 1))
    d, i = cKDTree(V['p']).query(P, workers=-1)
    x = core == 0
    when[x], tone[x] = V['t'][i[x]], V['tone'][i[x]]
    d, i = cKDTree(S[0]).query(P, workers=-1)
    line = np.clip(1 - d / (S[1][i] * 2.4 + 1e-5), 0, 1)
    k = m['h']['size']
    J = m['J']
    tors = np.isin(by, ['chest', 'spine', 'pelvis', 'rclav', 'lclav']) & np.isin(part, (BODY, MARK))
    lo, hi = J['pelvis'][1] + .02, J['ruparm'][1]
    y = (P[:, 1] - lo) / (hi - lo)
    y = y + .05 * np.sin(P[:, 2] * 40 / k) * np.sin(P[:, 0] * 31 / k + 1)
    opn = tors * smooth(.18, .36, y) * (1 - smooth(.86, 1.05, y))
    for arr, c in ((A, (core, when / 1.4, line, S[2][i])), (B, (near, share(m, P, by, h, part), opn, tone))):
        for q, z in enumerate(c):
            arr[yy, xx, q] = np.clip(z, 0, 1)
    # bleed over the seams
    idx = distance_transform_edt(own < 0, return_distances=False, return_indices=True)
    os.makedirs(OUT, exist_ok=True)
    for arr, z in ((A, 'a'), (B, 'b')):
        arr = arr[tuple(idx)]
        Image.fromarray((arr * 255 + .5).astype('u1'), 'RGBA').save(os.path.join(OUT, f'{name}_{z}.webp'), lossless=True, exact=True, method=5)
    K = skeleton(m, s)
    flat = np.concatenate(threads).astype('<u4')
    # atlas rows run down in Godot as well
    out = [vmap.astype('<u4'), (px / SIZE).astype('<f4'), fi[:, [0, 2, 1]].astype('<u4'),
           np.array(K.v, '<f4'), np.array(K.n, '<f4'), np.array(K.w, '<f4'), np.array(K.b, '<u4'), np.array(K.h, '<f4'), np.array(K.f, '<u4'),
           np.array([len(t) for t in threads], '<u4'), flat]
    keys = ['map', 'uv', 'tris', 'bpos', 'bnrm', 'bweight', 'bbone', 'bkind', 'btris', 'tlen', 'tvert']
    head = json.dumps(dict(name=name, verts=int(m['h']['verts']), counts={a: int(b.size) for a, b in zip(keys, out)}), separators=(',', ':')).encode()
    head += b' ' * (-len(head) % 4)
    with open(os.path.join(OUT, name + '.wgt'), 'wb') as fh:
        fh.write(b'WGT1' + struct.pack('<I', len(head)) + head)
        for b in out:
            fh.write(b.tobytes())
    print('  ', len(vmap), 'corners,', len(K.v), 'bone vertices,', round(time.time() - t0), 's')


if __name__ == '__main__':
    for n in sys.argv[1:] or ['vane', 'brunt', 'imago', 'fray']:
        build(n)
