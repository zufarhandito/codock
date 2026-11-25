"""Cozy Riverbank 24 master palette and strict pixel-art Canvas helper."""

from __future__ import annotations
from pathlib import Path
from typing import Dict, Iterable, List, Optional, Sequence, Tuple
from PIL import Image

RGBA = Tuple[int, int, int, int]
RGB = Tuple[int, int, int]

PALETTE_HEX: Dict[str, str] = {
    "ink_plum": "#241F2B",
    "deep_slate": "#3B3749",
    "muted_stone": "#636073",
    "bark_dark": "#4E3228",
    "cedar_base": "#7A4E3B",
    "oak_warm": "#A97553",
    "sand_highlight": "#D7AD82",
    "moss_shadow": "#2E4A3D",
    "pine_base": "#497353",
    "sage_leaf": "#79A368",
    "sprout_tip": "#B5CE84",
    "river_deep": "#2B4C66",
    "river_mid": "#3F7491",
    "river_shallow": "#65A3B5",
    "water_foam": "#CBE3E6",
    "cream_paper": "#F4EBD9",
    "parchment_mid": "#DEC9A8",
    "peach_skin": "#EBB896",
    "terracotta": "#C76852",
    "denim_cozy": "#4C6B8A",
    "coral_fish": "#E67E5A",
    "amber_gold": "#F0B954",
    "honey_glow": "#FFF0A6",
    "soft_berry": "#B55068",
}


def hex_to_rgba(h: str) -> RGBA:
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), 255)


TRANSPARENT: RGBA = (0, 0, 0, 0)

C: Dict[str, RGBA] = {k: hex_to_rgba(v) for k, v in PALETTE_HEX.items()}
VALID_RGB: set[RGB] = {(r, g, b) for (r, g, b, _) in C.values()}

# Convenient single-character key map for hand-crafted pixel grids
KEY_MAP: Dict[str, RGBA] = {
    ".": TRANSPARENT,
    " ": TRANSPARENT,
    "K": C["ink_plum"],
    "S": C["deep_slate"],
    "M": C["muted_stone"],
    "B": C["bark_dark"],
    "C": C["cedar_base"],
    "O": C["oak_warm"],
    "N": C["sand_highlight"],
    "g": C["moss_shadow"],
    "G": C["pine_base"],
    "L": C["sage_leaf"],
    "l": C["sprout_tip"],
    "R": C["river_deep"],
    "r": C["river_mid"],
    "w": C["river_shallow"],
    "W": C["water_foam"],
    "P": C["cream_paper"],
    "p": C["parchment_mid"],
    "F": C["peach_skin"],
    "T": C["terracotta"],
    "D": C["denim_cozy"],
    "f": C["coral_fish"],
    "A": C["amber_gold"],
    "H": C["honey_glow"],
    "E": C["soft_berry"],
}


class Canvas:
    """Strict 1:1 RGBA pixel canvas enforcing Cozy Riverbank 24 and binary alpha."""

    def __init__(self, width: int, height: int) -> None:
        self.w = width
        self.h = height
        self.px: List[List[RGBA]] = [
            [TRANSPARENT for _ in range(width)] for _ in range(height)
        ]

    def copy(self) -> "Canvas":
        out = Canvas(self.w, self.h)
        out.px = [row[:] for row in self.px]
        return out

    def in_bounds(self, x: int, y: int) -> bool:
        return 0 <= x < self.w and 0 <= y < self.h

    def get(self, x: int, y: int) -> RGBA:
        if not self.in_bounds(x, y):
            return TRANSPARENT
        return self.px[y][x]

    def put(self, x: int, y: int, color: RGBA | str) -> None:
        if not self.in_bounds(x, y):
            return
        rgba = C[color] if isinstance(color, str) else color
        if rgba[3] not in (0, 255):
            raise ValueError(f"Non-binary alpha {rgba}")
        if rgba[3] == 255 and rgba[:3] not in VALID_RGB:
            raise ValueError(f"Off-palette color {rgba}")
        self.px[y][x] = rgba

    def rect(self, x: int, y: int, w: int, h: int, color: RGBA | str) -> None:
        for yy in range(y, y + h):
            for xx in range(x, x + w):
                self.put(xx, yy, color)

    def hline(self, x: int, y: int, length: int, color: RGBA | str) -> None:
        for xx in range(x, x + length):
            self.put(xx, y, color)

    def vline(self, x: int, y: int, length: int, color: RGBA | str) -> None:
        for yy in range(y, y + length):
            self.put(x, yy, color)

    def line(self, x0: int, y0: int, x1: int, y1: int, color: RGBA | str) -> None:
        """Crisp Bresenham integer pixel line."""
        dx = abs(x1 - x0)
        dy = -abs(y1 - y0)
        sx = 1 if x0 < x1 else -1
        sy = 1 if y0 < y1 else -1
        err = dx + dy
        x, y = x0, y0
        while True:
            self.put(x, y, color)
            if x == x1 and y == y1:
                break
            e2 = 2 * err
            if e2 >= dy:
                err += dy
                x += sx
            if e2 <= dx:
                err += dx
                y += sy

    def ellipse(
        self,
        cx: float,
        cy: float,
        rx: float,
        ry: float,
        color: RGBA | str,
    ) -> None:
        for y in range(int(cy - ry - 1), int(cy + ry + 2)):
            for x in range(int(cx - rx - 1), int(cx + rx + 2)):
                nx = (x - cx) / rx if rx > 0 else 0.0
                ny = (y - cy) / ry if ry > 0 else 0.0
                if nx * nx + ny * ny <= 1.0:
                    self.put(x, y, color)

    def blit_grid(
        self,
        grid: Sequence[str],
        ox: int = 0,
        oy: int = 0,
        key_map: Optional[Dict[str, RGBA]] = None,
    ) -> None:
        kmap = key_map or KEY_MAP
        for dy, row in enumerate(grid):
            for dx, ch in enumerate(row):
                if ch in (".", " "):
                    continue
                if ch not in kmap:
                    raise KeyError(f"Unknown palette key '{ch}' at ({dx},{dy})")
                self.put(ox + dx, oy + dy, kmap[ch])

    def paste(self, other: "Canvas", ox: int = 0, oy: int = 0) -> None:
        for y in range(other.h):
            for x in range(other.w):
                col = other.px[y][x]
                if col[3] == 255:
                    self.put(ox + x, oy + y, col)

    def shifted(self, dx: int, dy: int) -> "Canvas":
        out = Canvas(self.w, self.h)
        out.paste(self, dx, dy)
        return out

    def outline(
        self,
        color: RGBA | str = "ink_plum",
        diagonal: bool = False,
        only_if_empty: bool = True,
    ) -> None:
        """Add 1px solid outline around all opaque pixels."""
        rgba = C[color] if isinstance(color, str) else color
        neighbors = [(-1, 0), (1, 0), (0, -1), (0, 1)]
        if diagonal:
            neighbors += [(-1, -1), (1, -1), (-1, 1), (1, 1)]
        to_paint: List[Tuple[int, int]] = []
        for y in range(self.h):
            for x in range(self.w):
                if only_if_empty and self.px[y][x][3] == 255:
                    continue
                for dx, dy in neighbors:
                    nx, ny = x + dx, y + dy
                    if self.in_bounds(nx, ny) and self.px[ny][nx][3] == 255:
                        to_paint.append((x, y))
                        break
        for x, y in to_paint:
            self.px[y][x] = rgba

    def to_image(self) -> Image.Image:
        img = Image.new("RGBA", (self.w, self.h))
        flat = [px for row in self.px for px in row]
        img.putdata(flat)
        return img

    def save(self, path: Path) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        self.to_image().save(path, format="PNG")


def assemble_strip(frames: Sequence[Canvas]) -> Canvas:
    assert frames, "Need at least one frame"
    fw, fh = frames[0].w, frames[0].h
    strip = Canvas(fw * len(frames), fh)
    for idx, frame in enumerate(frames):
        assert frame.w == fw and frame.h == fh
        strip.paste(frame, idx * fw, 0)
    return strip
