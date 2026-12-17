#!/usr/bin/env python3
"""Chroma-key a generated grid sheet and slice it into 152x152 pet frames.

usage: process-sprite.py <raw> <out_dir> <name> [--rows 2] [--cols 2] [--threshold 90]
writes <out_dir>/<name>-1.png ... in reading order.
"""
import argparse
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

SIZE = 152
PAD = 4  # matches existing frames: body spans 4..148, bottom at 148


def key_out(rgb: np.ndarray, threshold: float) -> np.ndarray:
    """Only background connected to the image border is removed, so pink
    blush/snout inside the body survives even if close to the key color."""
    corners = np.concatenate([rgb[:8, :8], rgb[:8, -8:], rgb[-8:, :8], rgb[-8:, -8:]]).reshape(-1, 3)
    bg = np.median(corners, axis=0)
    dist = np.linalg.norm(rgb.astype(float) - bg, axis=2)

    labels, _ = ndimage.label(dist < threshold)
    border = np.unique(np.concatenate([labels[0], labels[-1], labels[:, 0], labels[:, -1]]))
    outside = np.isin(labels, border[border > 0])

    alpha = np.where(outside, 0.0, 1.0)
    rim = ndimage.binary_dilation(outside, iterations=2) & ~outside
    alpha[rim] = np.clip((dist[rim] - threshold * 0.5) / threshold, 0, 1)
    return (alpha * 255).astype(np.uint8)


def drop_specks(alpha: np.ndarray) -> np.ndarray:
    labels, n = ndimage.label(alpha > 128)
    if n == 0:
        return alpha
    sizes = ndimage.sum(np.ones_like(labels), labels, range(1, n + 1))
    keep_ids = [i + 1 for i, s in enumerate(sizes) if s >= sizes.max() * 0.01]
    keep = ndimage.binary_dilation(np.isin(labels, keep_ids), iterations=3)
    return np.where(keep, alpha, 0).astype(np.uint8)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("raw")
    ap.add_argument("out_dir")
    ap.add_argument("name")
    ap.add_argument("--rows", type=int, default=2)
    ap.add_argument("--cols", type=int, default=2)
    ap.add_argument("--threshold", type=float, default=90)
    ap.add_argument("--lift", default="", help="per-frame lift in output px, e.g. 0,14,0,0 for a jump")
    ap.add_argument("--union", action="store_true", help="share one horizontal crop so the body does not jitter left/right (walk cycles)")
    ap.add_argument("--width", type=int, default=SIZE)
    ap.add_argument("--height", type=int, default=SIZE)
    args = ap.parse_args()

    rgb = np.array(Image.open(args.raw).convert("RGB"))
    alpha = key_out(rgb, args.threshold)
    h, w, _ = rgb.shape
    ch, cw = h // args.rows, w // args.cols

    raw = []
    for r in range(args.rows):
        for c in range(args.cols):
            ys, xs = slice(r * ch, (r + 1) * ch), slice(c * cw, (c + 1) * cw)
            raw.append(Image.fromarray(np.dstack([rgb[ys, xs], drop_specks(alpha[ys, xs])]), "RGBA"))
    boxes = [img.getbbox() for img in raw]
    if args.union:
        # align on the torso's back edge (top 60% of the body): legs move, the back doesn't.
        # vertical stays per-frame because rows of a generated sheet drift.
        backs = []
        for img, b in zip(raw, boxes):
            a = np.array(img.getchannel("A"))[b[1]:b[1] + int((b[3] - b[1]) * 0.6)]
            backs.append(int(np.nonzero((a > 128).any(axis=0))[0].max()))
        left = max(back - b[0] for back, b in zip(backs, boxes))
        right = max(b[2] - back for back, b in zip(backs, boxes))
        boxes = [(back - left, b[1], back + right, b[3]) for back, b in zip(backs, boxes)]
    cells = [img.crop(box) for img, box in zip(raw, boxes)]

    lifts = [int(v) for v in args.lift.split(",")] if args.lift else [0] * len(cells)
    width, height = args.width, args.height
    box_w, box_h = width - 2 * PAD, height - 2 * PAD
    scale = min(
        box_w / max(i.width for i in cells),
        min((box_h - lift) / i.height for i, lift in zip(cells, lifts)),
    )
    out = Path(args.out_dir)
    out.mkdir(parents=True, exist_ok=True)
    for n, (cell, lift) in enumerate(zip(cells, lifts), 1):
        sw, sh = round(cell.width * scale), round(cell.height * scale)
        frame = Image.new("RGBA", (width, height), (0, 0, 0, 0))
        top = height - PAD - sh - lift
        frame.alpha_composite(cell.resize((sw, sh), Image.LANCZOS), ((width - sw) // 2, top))
        frame.save(out / f"{args.name}-{n}.png")
        print(out / f"{args.name}-{n}.png", frame.getbbox())


if __name__ == "__main__":
    main()
