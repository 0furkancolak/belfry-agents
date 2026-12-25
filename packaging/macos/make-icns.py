#!/usr/bin/env python3
"""Writes icon.icns from square PNG files: make-icns.py OUTPUT PNG..."""

import struct
import sys

# One size can have two names: the plain one and the one for half the size on a Retina screen.
TYPES_BY_SIZE = {
    16: [b"icp4"],
    32: [b"icp5", b"ic11"],
    64: [b"ic12"],
    128: [b"ic07"],
    256: [b"ic08", b"ic13"],
    512: [b"ic09", b"ic14"],
    1024: [b"ic10"],
}


def block(name, content):
    return name + struct.pack(">I", len(content) + 8) + content


def blocks_of(path):
    with open(path, "rb") as file:
        png = file.read()
    if png[:8] != b"\x89PNG\r\n\x1a\n":
        sys.exit(f"{path} is not a PNG file")
    width, height = struct.unpack(">II", png[16:24])
    if width != height or width not in TYPES_BY_SIZE:
        sys.exit(f"{path} has the size {width}x{height}")
    return [block(name, png) for name in TYPES_BY_SIZE[width]]


output, *paths = sys.argv[1:]
blocks = [entry for path in paths for entry in blocks_of(path)]
with open(output, "wb") as file:
    file.write(block(b"icns", b"".join(blocks)))
