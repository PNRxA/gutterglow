"""Implicit surfaces, crisp pieces, decals and ribbons for the fighters, and the file format they go into.

Space: metres, x forward (the way the fighter looks), y up, +z the fighter's right side (towards the camera).
"""
import json
import struct
import numpy as np
import trimesh
import fast_simplification
from skimage import measure
from scipy.ndimage import map_coordinates

# part ids, the same numbers as `Part` in crates/stage/src/mesh.rs
BODY, HEAD, HAND, CLOTH, WEAPON, SCRAP, EYES, MARK, GEAR = range(9)


def V(*a):
    return np.array(a, dtype=float)


def unit(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


def mir(p):
    return V(p[0], p[1], -p[2])


def frame(a, h):
    """Rotation with columns x = a, z = h made square to it."""
    a = unit(a)
    h = unit(np.asarray(h, float) - a * np.dot(a, h))
    return np.stack([a, np.cross(h, a), h], 1)


class Prim:
    def __init__(self, fn, lo, hi, bone, k):
        self.fn, self.lo, self.hi, self.bone, self.k = fn, np.asarray(lo), np.asarray(hi), bone, k


def cone(a, b, ra, rb, bone, k=.03, flat=None, axis=None):
    """Round cone from a to b. `flat` squeezes it along `axis` (0..1)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ba = b - a
    l = np.linalg.norm(ba) + 1e-9
    u = ba / l
    ax = None
    if flat is not None:
        ax = unit(np.asarray(axis, float) - u * np.dot(u, axis))

    def fn(P):
        d = P - a
        y = d @ u
        q = d - y[..., None] * u
        if ax is not None:
            s = q @ ax
            q = q + (s * (1 / flat - 1))[..., None] * ax
        r = np.sqrt((q * q).sum(-1))
        t = np.clip(y / l, 0, 1)
        # exact enough: slope-corrected
        sl = (ra - rb) / l
        t = np.clip((y + r * sl) / l, 0, 1)
        yy = y - t * l
        out = np.sqrt(r * r + yy * yy) - (ra + (rb - ra) * t)
        return out * (flat if flat is not None and flat < 1 else 1) if ax is not None else out
    m = max(ra, rb)
    return Prim(fn, np.minimum(a, b) - m, np.maximum(a, b) + m, bone, k)


def ell(c, r, bone, k=.03, rot=None):
    c, r = np.asarray(c, float), np.asarray(r, float)
    R = np.eye(3) if rot is None else rot

    def fn(P):
        q = (P - c) @ R
        k0 = np.sqrt(((q / r) ** 2).sum(-1))
        k1 = np.sqrt(((q / (r * r)) ** 2).sum(-1)) + 1e-9
        return k0 * (k0 - 1) / k1
    m = r.max()
    return Prim(fn, c - m, c + m, bone, k)


def box(c, half, rnd, bone, k=.01, rot=None, taper=0.):
    c, half = np.asarray(c, float), np.asarray(half, float)
    R = np.eye(3) if rot is None else rot

    def fn(P):
        q = (P - c) @ R
        if taper:
            s = 1 - taper * np.clip(q[..., 0] / half[0], -1, 1)
            q = np.stack([q[..., 0], q[..., 1] / s, q[..., 2] / s], -1)
        d = np.abs(q) - (half - rnd)
        return np.sqrt((np.maximum(d, 0) ** 2).sum(-1)) + np.minimum(d.max(-1), 0) - rnd
    m = np.linalg.norm(half) * (1 + abs(taper))
    return Prim(fn, c - m, c + m, bone, k)


def smin(a, b, k):
    if k <= 0:
        return np.minimum(a, b)
    h = np.clip(.5 + .5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


class Layer:
    """Prims melted together; then grown, cut by functions (d = max(d, cut(P))) and dented by `bump`."""

    def __init__(self, prims, grow=0., cut=None, bump=None, k=.0, hollow=None):
        self.prims, self.grow, self.cut, self.bump, self.k, self.hollow = prims, grow, cut, bump, k, hollow

    def grid(self, org, vox, shape):
        out = np.full(shape, 1.0, np.float32)
        for p in self.prims:
            m = max(p.k, .03) + .05
            i0 = np.maximum(((p.lo - m - org) / vox).astype(int), 0)
            i1 = np.minimum(((p.hi + m - org) / vox).astype(int) + 2, shape)
            if (i1 <= i0).any():
                continue
            g = np.stack(np.meshgrid(*[org[a] + vox * np.arange(i0[a], i1[a]) for a in range(3)],
                                     indexing='ij'), -1)
            sl = tuple(slice(i0[a], i1[a]) for a in range(3))
            out[sl] = smin(p.fn(g), out[sl], p.k)
        return out

    def finish(self, d, P):
        d = d - self.grow
        if self.bump is not None:
            d = d + self.bump(P)
        if self.hollow:
            d = np.maximum(d, -(d + self.hollow))
        if self.cut is not None:
            d = np.maximum(d, self.cut(P))
        return d

    def at(self, P):
        out = np.full(P.shape[:-1], 1.0)
        for p in self.prims:
            out = smin(p.fn(P), out, p.k)
        return self.finish(out, P)


class Body:
    def __init__(self, layers):
        self.layers = layers
        self.prims = [p for l in layers for p in l.prims]

    def at(self, P):
        d = None
        for l in self.layers:
            e = l.at(P)
            d = e if d is None else smin(e, d, l.k)
        return d

    def mesh(self, vox, tris):
        lo = np.min([p.lo for p in self.prims], 0) - .06
        hi = np.max([p.hi for p in self.prims], 0) + .06
        shape = tuple(((hi - lo) / vox).astype(int) + 2)
        P = np.stack(np.meshgrid(*[lo[a] + vox * np.arange(shape[a], dtype=np.float32) for a in range(3)],
                                 indexing='ij'), -1)
        d = None
        for l in self.layers:
            e = l.finish(l.grid(lo, vox, shape), P)
            d = e if d is None else smin(e, d, l.k)
        v, f, _, _ = measure.marching_cubes(d.astype(np.float32), 0)
        v = v * vox + lo
        f = f[:, ::-1]
        # drop crumbs
        parts = trimesh.Trimesh(v, f, process=False).split(only_watertight=False)
        big = max(len(p.faces) for p in parts)
        parts = [p for p in parts if len(p.faces) > big * .01]
        m = trimesh.util.concatenate(parts)
        if m.volume < 0:
            m.invert()
        v, f = np.asarray(m.vertices, np.float32), np.asarray(m.faces)
        if len(f) > tris:
            v, f = fast_simplification.simplify(v, f, target_count=tris, agg=3)
        return v, f

    def normal(self, v, h=.006):
        g = np.stack([self.at(v + e) - self.at(v - e) for e in np.eye(3) * h], -1)
        return g / (np.linalg.norm(g, axis=1, keepdims=True) + 1e-9)

    def ao(self, v, n):
        o = np.zeros(len(v))
        for h, w in ((.03, .4), (.08, .35), (.18, .25)):
            o += w * np.clip(self.at(v + n * h) / h, 0, 1)
        return o

    def weights(self, v, sharp):
        by = {}
        for p in self.prims:
            d = p.fn(v)
            by[p.bone] = np.minimum(by[p.bone], d) if p.bone in by else d
        names = list(by)
        D = np.stack([by[n] for n in names], 1)
        D = D - D.min(1, keepdims=True)
        W = np.exp(-D / sharp)
        return names, W


class Fighter:
    def __init__(self, name, height, joints, info):
        """joints: list of (name, parent, xyz). info: extra data for the header."""
        self.name, self.height, self.info = name, height, info
        self.names = [j[0] for j in joints]
        self.joints = joints
        self.pos = {j[0]: np.asarray(j[2], float) for j in joints}
        self.child = {}
        for n, p, _ in joints:
            if p:
                self.child.setdefault(p, n)
        self.out = dict(pos=[], nrm=[], bone=[], w=[], a0=[], a1=[], uv=[])
        self.tri = []
        self.n = 0
        self.chains = []

    def bi(self, n):
        return self.names.index(n)

    def push(self, v, f, n, names, W, part, along, core, ao, uv=None, height=None, seed=0., rag=None):
        k = min(4, W.shape[1])
        o = np.argsort(-W, 1)[:, :k]
        w = np.take_along_axis(W, o, 1)
        w = np.where(w < .02 * w[:, :1], 0, w)
        w = w / w.sum(1, keepdims=True)
        idx = np.array([self.bi(b) for b in names])[o]
        if k < 4:
            w = np.pad(w, ((0, 0), (0, 4 - k)))
            idx = np.pad(idx, ((0, 0), (0, 4 - k)))
        c = len(v)
        h = np.clip(v[:, 1] / self.height, 0, 1) if height is None else height
        a = self.out
        a['pos'].append(v)
        a['nrm'].append(n)
        a['bone'].append(idx)
        a['w'].append(w)
        a['a0'].append(np.stack([np.full(c, part), h, along, core], 1))
        a['a1'].append(np.stack([ao, np.full(c, seed), np.zeros(c), np.zeros(c) if rag is None else rag], 1))
        a['uv'].append(np.zeros((c, 2)) if uv is None else uv)
        self.tri.append(np.asarray(f) + self.n)
        self.n += c

    def limb(self, v, names, W):
        """0..1 along the vertex's strongest bone, and distance from that bone's axis."""
        best = np.array(names)[W.argmax(1)]
        al, co = np.zeros(len(v)), np.zeros(len(v))
        for b in set(best):
            m = best == b
            a = self.pos[b]
            c = self.pos.get(self.child.get(b), a + V(0, .1, 0))
            u = c - a
            t = np.clip(((v[m] - a) @ u) / (u @ u + 1e-9), 0, 1)
            al[m] = t
            co[m] = np.linalg.norm(v[m] - a - t[:, None] * u, axis=1)
        return al, co

    def body(self, body, part, vox, tris, sharp=.022, smooth=2):
        v, f = body.mesh(vox, tris)
        n = body.normal(v)
        names, W = body.weights(v, sharp)
        W = W / W.sum(1, keepdims=True)
        # even the weights out over the surface
        E = trimesh.Trimesh(v, f, process=False).edges_unique
        for _ in range(smooth):
            S = W.copy()
            c = np.ones(len(v))
            np.add.at(S, E[:, 0], W[E[:, 1]])
            np.add.at(S, E[:, 1], W[E[:, 0]])
            np.add.at(c, E[:, 0], 1)
            np.add.at(c, E[:, 1], 1)
            W = S / c[:, None]
        al, co = self.limb(v, names, W)
        self.push(v, f, n, names, W, part, al, co, body.ao(v, n))
        return len(f)

    def hard(self, mesh, bone, part, along=None, seed=0., smooth=False):
        """A crisp piece that moves with one bone."""
        m = mesh.copy()
        if m.volume < 0:
            m.invert()
        if smooth:
            v, f, n = m.vertices, m.faces, m.vertex_normals
        else:
            v = m.vertices[m.faces].reshape(-1, 3)
            f = np.arange(len(v)).reshape(-1, 3)
            n = np.repeat(m.face_normals, 3, 0)
        W = np.ones((len(v), 1))
        al, co = self.limb(v, [bone], W)
        height = None
        if along is not None:
            al = along(v)
            if part in (WEAPON, MARK) and bone[:4] != 'rhan':
                height = .5 + .5 * np.abs(al)      # weapons fill last, from the hands outwards
        self.push(np.asarray(v), f, np.asarray(n), [bone], W, part, al, co, np.ones(len(v)), seed=seed, height=height)

    def decal(self, poly, org, right, up, body, bone, part, lift=.006, size=.02, depth=.6, bones=None, sharp=.022):
        """A flat outline thrown onto the body along right x up reversed; stands `lift` proud."""
        import shapely.geometry as sg
        pg = sg.Polygon(poly) if not hasattr(poly, 'exterior') else poly
        vv, ff = trimesh.creation.triangulate_polygon(pg, engine='earcut')
        v3 = np.c_[vv, np.zeros(len(vv))]
        v3, ff = trimesh.remesh.subdivide_to_size(v3, ff, size)
        m = trimesh.Trimesh(v3, ff, process=True)
        v3, ff = m.vertices, m.faces
        right, up = unit(right), unit(up)
        z = np.cross(right, up)
        P = org + v3[:, :1] * right + v3[:, 1:2] * up + z * depth
        t = np.zeros(len(P))
        for _ in range(60):
            t += body.at(P - z * t[:, None]) * .8
        t = np.minimum(t, depth * 1.6)
        P = P - z * t[:, None]
        n = body.normal(P)
        top = P + n * lift
        low = P - n * .012
        c = len(P)
        e = trimesh.Trimesh(v3, ff, process=False)
        fn = np.cross(v3[ff][:, 1] - v3[ff][:, 0], v3[ff][:, 2] - v3[ff][:, 0])[:, 2]
        ff = np.where((fn < 0)[:, None], ff[:, ::-1], ff)
        ed = np.concatenate([ff[:, [0, 1]], ff[:, [1, 2]], ff[:, [2, 0]]])
        key = {tuple(x) for x in ed}
        rim = np.array([x for x in key if (x[1], x[0]) not in key])
        side = np.concatenate([np.c_[rim[:, 1], rim[:, 0], rim[:, 0] + c], np.c_[rim[:, 1], rim[:, 0] + c, rim[:, 1] + c]])
        F = np.concatenate([ff, side])
        v = np.concatenate([top, low])
        if bone is None:
            names, W = body.weights(P, sharp)
        else:
            names, W = [bone], np.ones((c, 1))
        W = np.concatenate([W, W])
        al, co = self.limb(v, names, W)
        self.push(v, F, np.concatenate([n, n]), names, W, part, al, co, np.ones(2 * c))

    def chain(self, name, parent, pts, **kw):
        """A spring chain: bones name0..nameN-1 at pts. kw goes to the simulation (see chain.rs)."""
        first = len(self.names)
        for i, p in enumerate(pts):
            n = f'{name}{i}'
            self.names.append(n)
            self.joints.append((n, f'{name}{i-1}' if i else parent, tuple(map(float, p))))
            self.pos[n] = np.asarray(p, float)
            if i:
                self.child[f'{name}{i-1}'] = n
        self.chains.append(dict(name=name, first=first, count=len(pts), parent=parent, **kw))

    def tube(self, name, t0, t1, rows, place, part, seed=0., cross=8, rag=None):
        """A flat closed strip along a chain from joint t0 to t1. place(u) for u in 0..1 of this strip gives
        (side vector, half width, half thickness, offset along the side); rag(u) is how much it counts as a torn end."""
        ch = next(c for c in self.chains if c['name'] == name)
        n = ch['count']
        pts = np.array([self.pos[f'{name}{i}'] for i in range(n)])
        ring = np.linspace(0, 2 * np.pi, cross, endpoint=False)
        P, N, W, A, UV, G = [], [], [], [], [], []
        for r in range(rows + 1):
            u = r / rows
            t = t0 + (t1 - t0) * u
            i = min(int(t), n - 2)
            f = t - i
            p = pts[i] * (1 - f) + pts[i + 1] * f
            d = unit(pts[min(i + 1, n - 1)] - pts[max(i - (f < .5), 0)])
            side, a, b, off = place(u)
            s = unit(np.asarray(side, float) - d * np.dot(d, side))
            o = np.cross(d, s)
            for g in ring:
                P.append(p + s * (off + a * np.cos(g)) + o * b * np.sin(g))
                N.append(unit(s * np.cos(g) * b + o * np.sin(g) * a))
                w = np.zeros(n)
                x = np.clip(t - .5, 0, n - 2)
                k = int(np.floor(x))
                q = x - k
                q = q * q * (3 - 2 * q)
                w[k] += 1 - q
                w[min(k + 1, n - 2)] += q
                W.append(w)
                A.append(t / (n - 1))
                UV.append((t / (n - 1), .5 + .5 * np.cos(g)))
                G.append(rag(u) if rag else 0.)
        F = []
        for r in range(rows):
            for c in range(cross):
                a, b = r * cross + c, r * cross + (c + 1) % cross
                F += [(a, b, a + cross), (b, b + cross, a + cross)]
        for r, flip in ((0, 1), (rows, 0)):
            q = [r * cross + c for c in range(cross)]
            for c in range(1, cross - 1):
                F.append((q[0], q[c + 1], q[c]) if flip else (q[0], q[c], q[c + 1]))
        v, F = np.array(P), np.array(F)
        if trimesh.Trimesh(v, F, process=False).volume < 0:
            F = F[:, ::-1]
        names = [f'{name}{i}' for i in range(n)]
        self.push(v, F, np.array(N), names, np.array(W), part, np.array(A), np.zeros(len(v)), np.ones(len(v)),
                  np.array(UV), seed=seed, rag=np.array(G))

    def ribbon(self, name, width, thick, part, side, sub=3, cross=8, strips=0, start=.62, seed=0.):
        """A strip along a whole chain; its end is torn into `strips` pointed tongues from `start` (0..1) on."""
        n = next(c for c in self.chains if c['name'] == name)['count'] - 1
        end = start if strips else 1.
        self.tube(name, 0, n * end, max(2, int(round(n * sub * end))),
                  lambda u: (side, width(u * end) / 2, thick(u * end) / 2, 0.), part, seed, cross)
        rs = np.random.RandomState(int(abs(seed) * 100) + len(name))
        for k in range(strips):
            lane = (k + .5) / strips * 2 - 1
            last = 1 - .22 * rs.uniform() * (k != strips // 2)
            drift = rs.uniform(1.1, 1.7)
            t0 = end - .035

            def place(u, lane=lane, drift=drift, t0=t0, last=last):
                g = t0 + (last - t0) * u
                w = width(g) / 2
                nick = 1 - .35 * abs(np.sin(u * 9 + lane * 5)) * u
                return side, w / strips * 1.45 * (1.01 - u) ** .5 * nick + .003, thick(g) / 2 * (1 - .5 * u) + .001, w * lane * (1 + (drift - 1) * u)
            self.tube(name, n * t0, n * last, max(4, int(n * sub * (last - t0))), place, part, seed + .1 * (k + 1), 6, rag=lambda u: u)

    def heart(self, o, f):
        """How far the light has to go from the heart: over the skin, 0 in the chest, 1 at the ends of arms, legs, head
        and cloth alike; weapons go on from 1 to 1.3."""
        from scipy.sparse import coo_matrix
        from scipy.sparse.csgraph import dijkstra
        from scipy.spatial import cKDTree
        v = o['pos']
        n = len(v)
        c = np.asarray(self.info['heart'], float)
        tree = cKDTree(v)
        e = np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]], tree.query_pairs(.016, output_type='ndarray')])
        w = np.linalg.norm(v[e[:, 0]] - v[e[:, 1]], axis=1) + 1e-6
        names = np.array(self.names)[o['bone'][np.arange(n), o['w'].argmax(1)]]
        r = np.linalg.norm(v - c, axis=1)
        near = np.where((r < np.partition(r, 40)[40] * 1.9) & np.isin(names, ['chest', 'spine', 'neck', 'rclav', 'lclav']))[0]
        i = np.r_[e[:, 0], np.full(len(near), n)]
        j = np.r_[e[:, 1], near]
        d = dijkstra(coo_matrix((np.r_[w, r[near]], (i, j)), (n + 1, n + 1)).tocsr(), directed=False, indices=n)[:n]
        while np.isinf(d).any():        # pieces that touch nothing go on from the nearest vertex
            out, inn = np.where(np.isinf(d))[0], np.where(~np.isinf(d))[0]
            q, k = cKDTree(v[inn]).query(v[out])
            a = q.argmin()
            comp = dijkstra(coo_matrix((w, (e[:, 0], e[:, 1])), (n, n)).tocsr(), directed=False, indices=out[a])
            m = np.isinf(d) & ~np.isinf(comp)
            d[m] = d[inn[k[a]]] + q[a] + comp[m]
        chains = [c['name'] for c in self.chains]

        def region(b):
            for q in sorted(chains, key=len, reverse=True):
                if b.startswith(q) and b[len(q):].isdigit():
                    return q
            if b in ('neck', 'head'):
                return 'head'
            if b.startswith('weapon'):
                return 'weapon'
            if b[0] in 'rl' and b[1:] in ('thigh', 'shin', 'foot', 'toe', 'toeend'):
                return b[0] + 'leg'
            if b[0] in 'rl' and b[1:] != 'clav':
                return b[0] + 'arm'
            return 'torso'
        reg = np.array([region(b) for b in names])
        part = o['a0'][:, 0]
        reg[part == WEAPON] = 'weapon'
        ref = max(d[(reg == 'rleg') | (reg == 'lleg')])
        h = d / ref
        for g in set(reg) - {'torso'}:
            m = reg == g
            lo, hi = np.percentile(d[m], 1), d[m].max()
            x = np.clip((d[m] - lo) / (hi - lo + 1e-9), 0, 1)
            if g == 'weapon':
                h[m] = 1 + .3 * np.abs(o['a0'][m, 2])
            else:
                s = min(lo / ref, .8)
                h[m] = s + (1 - s) * x
        for _ in range(4):
            a, k = h.copy(), np.ones(n)
            for p, q in ((0, 1), (1, 0)):
                np.add.at(a, e[:, p], h[e[:, q]])
                np.add.at(k, e[:, p], 1)
            h = np.where(reg == 'weapon', h, a / k)
        return h

    def save(self, path):
        o = {k: np.concatenate(v) for k, v in self.out.items()}
        o['a1'][:, 2] = self.heart(o, np.concatenate(self.tri))
        k = self.info.setdefault('size', 1.)
        o['pos'] = o['pos'] * k
        o['a0'][:, 3] *= k
        self.joints = [(n, p, np.asarray(x) * k) for n, p, x in self.joints]
        self.height *= k
        f = np.concatenate(self.tri).astype('<u4')
        head = dict(name=self.name, height=self.height, verts=int(self.n), tris=len(f),
                    bones=[dict(name=n, parent=self.names.index(p) if p else -1, pos=list(map(float, x)))
                           for n, p, x in self.joints], chains=self.chains, **self.info)
        h = json.dumps(head, separators=(',', ':')).encode()
        h += b' ' * (-len(h) % 4)
        with open(path, 'wb') as fh:
            fh.write(b'GGF2' + struct.pack('<I', len(h)) + h)
            for k, t in (('pos', '<f4'), ('nrm', '<f4'), ('w', '<f4'), ('a0', '<f4'), ('a1', '<f4'), ('uv', '<f4'), ('bone', '<u4')):
                fh.write(o[k].astype(t).tobytes())
            fh.write(f.tobytes())
        print(self.name, 'vertices', self.n, 'triangles', len(f), 'bones', len(self.names))


# --- crisp pieces -------------------------------------------------------------------------------------------------

def place(m, c, a=(1, 0, 0), h=(0, 0, 1)):
    """Move a piece: its x axis goes to a, its z towards h."""
    T = np.eye(4)
    T[:3, :3] = frame(a, h)
    T[:3, 3] = c
    m = m.copy()
    m.apply_transform(T)
    return m


def slab(size, bevel=.01, taper=0.):
    """A box with bevelled edges (convex hull); taper narrows y and z towards +x."""
    h = np.asarray(size, float) / 2
    pts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                for a in range(3):
                    p = h - bevel
                    p = p.copy()
                    p[a] = h[a]
                    q = p * (sx, sy, sz)
                    s = 1 - taper * q[0] / h[0]
                    pts.append((q[0], q[1] * s, q[2] * s))
    return trimesh.convex.convex_hull(np.array(pts))


def rod(r, l, n=10, r2=None, bevel=0.):
    """A cylinder along x from 0 to l."""
    r2 = r if r2 is None else r2
    pts = []
    for x, s in ((0, r - bevel), (bevel, r), (l - bevel, r2), (l, r2 - bevel)):
        for i in range(n):
            g = 2 * np.pi * (i + .5) / n
            pts.append((x, s * np.cos(g), s * np.sin(g)))
    return trimesh.convex.convex_hull(np.array(pts))


def pipe(path, r, n=8):
    """A bent tube through points, closed."""
    path = np.asarray(path, float)
    r = np.broadcast_to(r, len(path))
    vs, fs = [], []
    ref = V(.3, .5, .81)
    for i, p in enumerate(path):
        d = unit(path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)])
        s = unit(np.cross(d, ref))
        o = np.cross(d, s)
        for j in range(n):
            g = 2 * np.pi * j / n
            vs.append(p + r[i] * (s * np.cos(g) + o * np.sin(g)))
    for i in range(len(path) - 1):
        for j in range(n):
            a, b = i * n + j, i * n + (j + 1) % n
            fs += [(a, b, a + n), (b, b + n, a + n)]
    for i, fl in ((0, 1), (len(path) - 1, 0)):
        for j in range(1, n - 1):
            a, b, c = i * n, i * n + j, i * n + j + 1
            fs.append((a, c, b) if fl else (a, b, c))
    m = trimesh.Trimesh(vs, fs, process=False)
    if m.volume < 0:
        m.invert()
    return m


def plate(poly, thick, bend=None, size=.05):
    """An outline in xy with thickness in z; `bend(P)` warps it."""
    import shapely.geometry as sg
    pg = sg.Polygon(poly)
    m = trimesh.creation.extrude_polygon(pg, thick, engine='earcut')
    v, f = trimesh.remesh.subdivide_to_size(m.vertices, m.faces, size)
    v[:, 2] -= thick / 2
    if bend is not None:
        v = bend(v)
    return trimesh.Trimesh(v, f, process=True)


def torus(R, r, n=22, m=8, tread=0.):
    vs, fs = [], []
    for i in range(n):
        a = 2 * np.pi * i / n
        for j in range(m):
            b = 2 * np.pi * j / m
            q = r * (1 + (tread if i % 2 and np.cos(b) > .3 else 0))
            vs.append(((R + q * np.cos(b)) * np.cos(a), (R + q * np.cos(b)) * np.sin(a), q * np.sin(b) * 1.15))
    for i in range(n):
        for j in range(m):
            a, b = i * m + j, i * m + (j + 1) % m
            c, d = ((i + 1) % n) * m + j, ((i + 1) % n) * m + (j + 1) % m
            fs += [(a, c, b), (b, c, d)]
    t = trimesh.Trimesh(vs, fs, process=False)
    if t.volume < 0:
        t.invert()
    return t


def noise(P, f, seed=0):
    """Cheap smooth noise, about -1..1."""
    s = 0
    r = np.random.RandomState(seed)
    for _ in range(5):
        k = r.normal(size=3) * f
        s = s + np.sin(P @ k + r.uniform(0, 7))
    return s / 2.6
