"""skin_weights.py in.npz out.npz: geodesic voxel binding (Dionne & de Lasa 2013).

in:  v (n,3), f (m,3), a (b,3) bone heads, b (b,3) bone tails, voxel, power, cap (index of the head bone or -1), cap_z
out: w (n,b). Distances run through the solid body, so an arm never drags the hip it hangs next to.
"""
import sys, numpy as np
from scipy import ndimage, sparse
from scipy.sparse.csgraph import dijkstra
from scipy.spatial import cKDTree
d = np.load(sys.argv[1]); V, F, A, B, h = d["v"].astype(np.float64), d["f"], d["a"], d["b"], float(d["voxel"]); power = float(d["power"])
lo = V.min(0) - 3 * h; dim = np.ceil((V.max(0) - lo) / h).astype(int) + 4
shell = np.zeros(dim, bool); T = V[F]; edge = np.linalg.norm(T - np.roll(T, 1, 1), axis=2).max(1); n = np.clip(np.ceil(edge / (h * .5)).astype(int), 1, 64)
for k in np.unique(n):
    i, j = np.meshgrid(np.arange(k + 1), np.arange(k + 1), indexing="ij"); s = i + j <= k; u, w = i[s] / k, j[s] / k; t = T[n == k]
    p = (t[:, None, 0] * (1 - u - w)[None, :, None] + t[:, None, 1] * u[None, :, None] + t[:, None, 2] * w[None, :, None]).reshape(-1, 3)
    shell[tuple(((p - lo) / h).astype(int).T)] = True
lab, _ = ndimage.label(~shell); solid = lab != lab[0, 0, 0]
idx = -np.ones(dim, np.int64); cells = np.argwhere(solid); idx[solid] = np.arange(len(cells)); centre = lo + (cells + .5) * h
rows, cols, vals = [], [], []
for off in [(x, y, z) for x in (-1, 0, 1) for y in (-1, 0, 1) for z in (-1, 0, 1) if (x, y, z) > (0, 0, 0)]:
    q = cells + off; ok = ((q >= 0) & (q < dim)).all(1); to = np.full(len(cells), -1); to[ok] = idx[tuple(q[ok].T)]; m = to >= 0
    rows.append(np.nonzero(m)[0]); cols.append(to[m]); vals.append(np.full(m.sum(), h * np.linalg.norm(off)))
G = sparse.csr_matrix((np.concatenate(vals), (np.concatenate(rows), np.concatenate(cols))), shape=(len(cells),) * 2)
tree = cKDTree(centre); _, vc = tree.query(V); D = np.empty((len(V), len(A)))
for i, (a, b) in enumerate(zip(A, B)):
    m = max(2, int(np.linalg.norm(b - a) / (h * .5))); seg = a + (b - a) * np.linspace(.06, .94, m)[:, None]; off, cell = tree.query(seg)
    dist = dijkstra(G, directed=False, indices=np.unique(cell), min_only=True); near = np.linalg.norm(V - (a + np.clip(((V - a) @ (b - a)) / max(((b - a) ** 2).sum(), 1e-9), 0, 1)[:, None] * (b - a)), axis=1)
    D[:, i] = np.maximum(dist[vc], near)
D[~np.isfinite(D)] = 9.0; W = 1 / np.maximum(D, h * .6) ** power
cap = int(d["cap"])
W /= W.sum(1, keepdims=True)
E = np.unique(np.sort(np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]]), 1), axis=0); deg = np.bincount(E.ravel(), minlength=len(V))[:, None]
for _ in range(int(d["smooth"])):
    acc = np.zeros_like(W); np.add.at(acc, E[:, 0], W[E[:, 1]]); np.add.at(acc, E[:, 1], W[E[:, 0]]); W = .5 * W + .5 * acc / np.maximum(deg, 1)
if cap >= 0:  # the face never bends
    k = np.clip((V[:, 2] - float(d["cap_z"])) / (3 * h), 0, 1)[:, None]; one = np.zeros_like(W); one[:, cap] = 1; W = W * (1 - k) + one * k
np.savez(sys.argv[2], w=W); print("WEIGHTS", len(V), "verts", len(cells), "voxels")
