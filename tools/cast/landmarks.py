"""landmarks.py front.png out.json: 133 whole-body keypoints of the largest figure (pixels + score)."""
import json, sys, cv2, numpy as np
from rtmlib import Wholebody
im = cv2.imread(sys.argv[1]); k, s = Wholebody(to_openpose=False, mode="performance", backend="onnxruntime", device="cpu")(im)
i = int(np.argmax([np.ptp(p[:, 1]) for p in k])); json.dump({"kp": k[i].tolist(), "score": s[i].tolist()}, open(sys.argv[2], "w"))
