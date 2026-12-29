"""front_paint.py front.png sheet.png aligned.png colour.json
Bends the painted sheet onto the model's own front view (flat colours on magenta) and finds the colour change
that takes the model's texture to the sheet's palette."""
import json, sys
import cv2, numpy as np
front, sheet = cv2.imread(sys.argv[1]), cv2.imread(sys.argv[2]); H, W = front.shape[:2]
fm = (np.abs(front.astype(int) - (255, 0, 255)).sum(2) > 60).astype(np.uint8); fm = cv2.morphologyEx(fm, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))
lab = cv2.cvtColor(sheet, cv2.COLOR_BGR2LAB).astype(np.float32); edge = np.concatenate([lab[:40].reshape(-1, 3), lab[:, :30].reshape(-1, 3), lab[:, -30:].reshape(-1, 3)]); bg = np.median(edge, 0)
d = lab - bg; far = np.sqrt((d[..., 0] * .45) ** 2 + (d[..., 1] * 1.6) ** 2 + (d[..., 2] * 1.6) ** 2); sm = (far > 11).astype(np.uint8)
n, l, st, _ = cv2.connectedComponentsWithStats(cv2.morphologyEx(sm, cv2.MORPH_CLOSE, np.ones((9, 9), np.uint8))); sm = (l == 1 + st[1:, 4].argmax()).astype(np.uint8)
box = lambda m: (np.nonzero(m.any(0))[0][[0, -1]], np.nonzero(m.any(1))[0][[0, -1]])
(fx, fy), (sx, sy) = box(fm), box(sm); kx, ky = (sx[1] - sx[0]) / (fx[1] - fx[0]), (sy[1] - sy[0]) / (fy[1] - fy[0]); print("scale x/y %.3f %.3f" % (kx, ky))
A = np.array([[ky, 0, sx.mean() - fx.mean() * ky], [0, ky, sy[0] - fy[0] * ky]], np.float32)  # front pixel -> sheet pixel
prep = lambda im, m: cv2.GaussianBlur(cv2.cvtColor(np.where(m[..., None] > 0, im, 128).astype(np.uint8), cv2.COLOR_BGR2GRAY), (0, 0), 3).astype(np.float32)
try:
    cc, A = cv2.findTransformECC(prep(front, fm), prep(sheet, sm), A, cv2.MOTION_AFFINE, (cv2.TERM_CRITERIA_EPS | cv2.TERM_CRITERIA_COUNT, 200, 1e-5), cv2.dilate(sm, np.ones((25, 25), np.uint8)) * 255, 5); print("match %.3f" % cc)
except cv2.error as e: print("affine only from the outline:", str(e)[:80])
flat = cv2.warpAffine(sheet, A, (W, H), flags=cv2.INTER_CUBIC | cv2.WARP_INVERSE_MAP, borderMode=cv2.BORDER_REPLICATE)
flow = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM); flow.setFinestScale(1); flow.setPatchSize(12)
g = lambda im: cv2.createCLAHE(3, (8, 8)).apply(cv2.cvtColor(np.where(fm[..., None] > 0, im, 128).astype(np.uint8), cv2.COLOR_BGR2GRAY))
f = flow.calc(g(front), g(flat), None); wgt = cv2.GaussianBlur(fm.astype(np.float32), (0, 0), 9) + 1e-3; f = cv2.GaussianBlur(f * fm[..., None], (0, 0), 9) / wgt[..., None]
m = np.linalg.norm(f, axis=2); f *= np.minimum(1, 26 / np.maximum(m, 1e-3))[..., None]; print("bend px median %.1f p95 %.1f" % (np.median(m[fm > 0]), np.percentile(m[fm > 0], 95)))
gx, gy = np.meshgrid(np.arange(W, dtype=np.float32), np.arange(H, dtype=np.float32)); out = cv2.remap(flat, gx + f[..., 0], gy + f[..., 1], cv2.INTER_CUBIC, borderMode=cv2.BORDER_REPLICATE)
smw = cv2.remap(cv2.warpAffine(sm, A, (W, H), flags=cv2.INTER_NEAREST | cv2.WARP_INVERSE_MAP), gx + f[..., 0], gy + f[..., 1], cv2.INTER_NEAREST)
inside = cv2.erode(fm & smw, np.ones((5, 5), np.uint8)); alpha = cv2.GaussianBlur(cv2.erode(inside, np.ones((7, 7), np.uint8)).astype(np.float32), (0, 0), 2.5)
cv2.imwrite(sys.argv[3], np.dstack([out, (alpha * 255).astype(np.uint8)]))
a, b = (np.float32(cv2.GaussianBlur(x, (0, 0), 4)[inside > 0][:, ::-1] / 255.0) ** 2.2 for x in (front, out)); X = np.c_[a, np.ones(len(a))]; w = np.ones(len(a)); I = np.vstack([np.eye(3), np.zeros(3)])
for _ in range(6):  # robust fit, held near plain identity
    M = np.linalg.solve((X * w[:, None]).T @ X + len(a) * np.diag([.004, .004, .004, .02]), (X * w[:, None]).T @ b + len(a) * np.diag([.004, .004, .004, .02]) @ I); r = np.linalg.norm(X @ M - b, axis=1); w = 1 / (1 + (r / .05) ** 2)
json.dump(M.tolist(), open(sys.argv[4], "w")); print("colour matrix", np.round(M, 2).tolist(), "error %.3f -> %.3f" % (np.abs(a - b).mean(), np.abs(X @ M - b).mean()))
