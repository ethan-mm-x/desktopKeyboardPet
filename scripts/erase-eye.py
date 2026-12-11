#!/usr/bin/env python3
"""Erase the eye dash from pet frames and report each eye center.

usage: erase-eye.py <out_dir> <frame.png>... [--box x0,y0,x1,y1]
writes <out_dir>/noeye-N.png and prints the per-frame eye centers as JSON,
ready to paste into pet.json `eyes.anchors`.
"""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("out_dir")
    ap.add_argument("frames", nargs="+")
    ap.add_argument("--box", default="32,96,50,112")
    args = ap.parse_args()
    x0, y0, x1, y1 = map(int, args.box.split(","))

    out = Path(args.out_dir)
    out.mkdir(parents=True, exist_ok=True)
    anchors = []
    for n, path in enumerate(args.frames, 1):
        px = np.array(Image.open(path).convert("RGBA"))
        reg = px[y0:y1, x0:x1].astype(int)
        lum = reg[..., :3].sum(-1)
        body = np.median(reg[lum > 450][:, :3], axis=0)
        # eye = pixels clearly darker than the body fill, grown to cover AA edge
        eye = ndimage.binary_dilation(lum < body.sum() - 120, iterations=1)
        ys, xs = np.nonzero(eye)
        anchors.append([round(float(xs.mean()) + x0, 1), round(float(ys.mean()) + y0, 1)])
        reg[eye, :3] = body
        px[y0:y1, x0:x1] = reg.astype(np.uint8)
        Image.fromarray(px, "RGBA").save(out / f"noeye-{n}.png")
    print(json.dumps(anchors))


if __name__ == "__main__":
    main()
