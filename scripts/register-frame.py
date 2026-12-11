#!/usr/bin/env python3
"""Fit a frame from another generated sheet onto a reference frame.

Different sheets draw the pet at slightly different sizes; mixing them makes
the body pulse. This scales <src> so its torso (top 60% of the body) has the
same width as <ref>'s, then aligns the torso back edge and the body bottom.

usage: register-frame.py <ref.png> <src.png> <out.png> [--lift 0]
"""
import argparse

import numpy as np
from PIL import Image

SIZE = 152
PAD = 4


def torso(img: Image.Image) -> tuple[int, int, int, int]:
    """(left, back, top, bottom) of the body; legs only live in the bottom 40%."""
    a = np.array(img.getchannel("A")) > 128
    rows = np.nonzero(a.any(axis=1))[0]
    top, bottom = int(rows.min()), int(rows.max())
    cols = np.nonzero(a[top:top + int((bottom - top) * 0.6)].any(axis=0))[0]
    return int(cols.min()), int(cols.max()), top, bottom


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("ref")
    ap.add_argument("src")
    ap.add_argument("out")
    ap.add_argument("--lift", type=int, default=0)
    args = ap.parse_args()

    ref, src = Image.open(args.ref).convert("RGBA"), Image.open(args.src).convert("RGBA")
    rl, rb, _, _ = torso(ref)
    sl, sb, _, _ = torso(src)
    scale = (rb - rl) / (sb - sl)
    scaled = src.resize((round(src.width * scale), round(src.height * scale)), Image.LANCZOS)
    _, back, _, bottom = torso(scaled)

    frame = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    frame.alpha_composite(scaled, (rb - back, SIZE - PAD - args.lift - bottom - 1))
    frame.save(args.out)
    print(args.out, frame.getbbox(), f"scale={scale:.3f}")


if __name__ == "__main__":
    main()
