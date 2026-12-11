#!/usr/bin/env python3
"""Swing a leg zone of a frame by shearing it horizontally.

The generator keeps drawing the same hind-leg pose in every walk frame. This
shears the zone below the belly line: rows at --hip stay put, the bottom row
moves by --dx px (positive = toward the tail, since the art faces left), so the
body outline stays seamless.

usage: swing-legs.py <in.png> <out.png> --dx 5 [--hip 126] [--x0 84] [--x1 152]
"""
import argparse

from PIL import Image

SIZE = 152


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("out")
    ap.add_argument("--dx", type=float, required=True)
    ap.add_argument("--hip", type=int, default=126)
    ap.add_argument("--x0", type=int, default=84)
    ap.add_argument("--x1", type=int, default=SIZE)
    args = ap.parse_args()

    img = Image.open(args.src).convert("RGBA")
    box = (args.x0, args.hip, args.x1, img.height)
    zone = img.crop(box)
    h = zone.height
    # output (x, y) samples source (x - k*y, y): bottom row shifted by dx
    k = args.dx / max(1, h - 1)
    sheared = zone.transform(zone.size, Image.AFFINE, (1, -k, 0, 0, 1, 0), resample=Image.BICUBIC)

    out = img.copy()
    out.paste((0, 0, 0, 0), box)
    out.alpha_composite(sheared, (args.x0, args.hip))
    out.save(args.out)
    print(args.out, out.getbbox())


if __name__ == "__main__":
    main()
