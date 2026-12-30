#!/usr/bin/env python3
"""Restore editable generated Rust outline tables from their compressed sources."""
from gzip import open as gzip_open
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODULES = (
    "glyph_outlines",
    "modifier_outlines",
    "modifier_block_outlines",
)

for module in MODULES:
    source = ROOT / "data" / "outlines" / f"{module}.rs.gz"
    destination = ROOT / "src" / f"{module}.rs"
    with gzip_open(source, "rb") as compressed, destination.open("wb") as restored:
        restored.write(compressed.read())
    print(f"restored {destination.relative_to(ROOT)}")