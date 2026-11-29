"""Generate the official Codock Windows application icon (`assets/app_icon.ico`)
and a crisp 256x256 visual preview (`preview/app_icon_preview.png`).

Strictly uses the `Cozy Riverbank 24` palette and crisp nearest-neighbor scaling
across all standard Windows ICO sizes (16, 32, 48, 64, 128, 256).
"""
from pathlib import Path
import struct
import io
from PIL import Image

from palette import Canvas, VALID_RGB

ROOT = Path(__file__).resolve().parent.parent


def make_codock_icon_32() -> Canvas:
    """32x32 cozy pixel-art icon: Si Kodock smiling on a lilypad over sparkling river
    inside a warm rounded wooden badge with a tiny bobber accent."""
    c = Canvas(32, 32)

    # 1. Rounded wooden medallion silhouette (x=2..29, y=2..29)
    for y in range(2, 30):
        for x in range(2, 30):
            # Cut 3px rounded corners for a friendly cozy badge shape
            dx = min(x - 2, 29 - x)
            dy = min(y - 2, 29 - y)
            if dx + dy < 3:
                continue
            c.put(x, y, "ink_plum")

    # Warm oak bezel (inset 1px)
    for y in range(3, 29):
        for x in range(3, 29):
            dx = min(x - 3, 28 - x)
            dy = min(y - 3, 28 - y)
            if dx + dy < 2:
                continue
            col = "amber_gold" if y <= 5 else ("oak_warm" if y < 24 else "cedar_base")
            c.put(x, y, col)

    # Inner dark outline ring + sky/water interior (x=5..26, y=5..26)
    for y in range(5, 27):
        for x in range(5, 27):
            dx = min(x - 5, 26 - x)
            dy = min(y - 5, 26 - y)
            if dx + dy < 1:
                continue
            if x in (5, 26) or y in (5, 26):
                c.put(x, y, "ink_plum")
            elif y <= 15:
                c.put(x, y, "water_foam" if y <= 9 else "river_shallow")
            else:
                c.put(x, y, "river_mid" if y <= 21 else "river_deep")

    # Soft morning sun glow top-left inside sky
    c.rect(7, 7, 3, 3, "honey_glow")
    c.put(7, 7, "cream_paper")
    c.put(11, 8, "cream_paper")
    c.put(12, 8, "cream_paper")

    # Water sparkles
    c.hline(7, 18, 3, "water_foam")
    c.hline(21, 19, 3, "water_foam")
    c.hline(8, 23, 4, "river_shallow")
    c.hline(19, 24, 4, "river_shallow")

    # 2. Lilypad raft (y=20..24)
    c.hline(9, 20, 14, "ink_plum")
    c.hline(8, 21, 16, "ink_plum")
    c.hline(8, 22, 16, "ink_plum")
    c.hline(9, 23, 14, "ink_plum")
    c.hline(10, 24, 12, "ink_plum")
    c.hline(9, 21, 14, "sage_leaf")
    c.hline(9, 22, 14, "pine_base")
    c.hline(10, 23, 12, "pine_base")
    c.hline(10, 21, 5, "sprout_tip")
    c.put(22, 21, "river_mid")  # classic lilypad notch

    # 3. Hero Si Kodock Frog (adorable, bold, readable even at 16x16!)
    # Sprite grid anchored at (x=7, y=8), 16x14
    frog = [
        "....KKK..KKK....",
        "...KGGK..KGGK...",
        "..KGWWK..KWWGK..",
        "..KGWKK..KKWGK..",
        "..KGGGGKKGGGGK..",
        ".KGGGGGGGGGGGGK.",
        ".KGgGGGGGGGGgGK.",
        ".KGGGKGGGGKGGGK.",
        ".KGGGGKKKKGGGGK.",
        "..KGGSSSSSSGGK..",
        "..KGGSSSSSSGGK..",
        ".KGGGKSSSSKGGGK.",
        ".KPPK.KKKK.KPPK.",
        "..KK........KK..",
    ]
    frog_map = {
        ".": None,
        "K": "ink_plum",
        "G": "sage_leaf",
        "g": "coral_fish",   # rosy cozy cheeks!
        "P": "pine_base",
        "S": "cream_paper",  # soft cream belly
        "W": "cream_paper",  # big bright eyes
    }
    ox, oy = 7, 8
    for ry, row in enumerate(frog):
        for rx, ch in enumerate(row):
            cname = frog_map.get(ch)
            if cname is not None:
                c.put(ox + rx, oy + ry, cname)

    # Extra crisp frog crown highlights
    c.put(ox + 4, oy + 1, "sprout_tip")
    c.put(ox + 11, oy + 1, "sprout_tip")
    c.hline(ox + 5, oy + 5, 6, "sprout_tip")
    # Cute tiny red-and-cream fishing bobber floating cleanly inside water (x=21..25, y=17..21)
    bobber = [
        ".KKK.",
        "KTCKK",
        "KCCCK",
        "KWWWK",
        ".KKK.",
    ]
    bmap = {".": None, "K": "ink_plum", "T": "terracotta", "C": "coral_fish", "W": "cream_paper"}
    for ry, row in enumerate(bobber):
        for rx, ch in enumerate(row):
            cname = bmap.get(ch)
            if cname is not None:
                c.put(21 + rx, 16 + ry, cname)
    c.put(22, 17, "honey_glow")

    # Sparkle glint top-right of bezel
    c.put(23, 7, "honey_glow")
    c.put(24, 6, "cream_paper")
    c.put(24, 8, "amber_gold")

    return c


def build_multi_size_ico(base_img: Image.Image, sizes: list[int], out_path: Path) -> None:
    """Write a crisp multi-resolution Windows ICO using PNG-in-ICO entries (nearest-neighbor)."""
    png_blobs: list[tuple[int, bytes]] = []
    for sz in sizes:
        if sz == base_img.width:
            im = base_img
        else:
            im = base_img.resize((sz, sz), Image.Resampling.NEAREST)
        buf = io.BytesIO()
        im.save(buf, format="PNG")
        png_blobs.append((sz, buf.getvalue()))

    count = len(png_blobs)
    header = struct.pack("<HHH", 0, 1, count)
    offset = 6 + 16 * count
    entries = bytearray()
    data = bytearray()
    for sz, blob in png_blobs:
        w_byte = 0 if sz >= 256 else sz
        h_byte = 0 if sz >= 256 else sz
        entries += struct.pack("<BBBBHHII", w_byte, h_byte, 0, 0, 1, 32, len(blob), offset)
        data += blob
        offset += len(blob)

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(header + bytes(entries) + bytes(data))


def main() -> None:
    canvas = make_codock_icon_32()
    # Strict palette & hard binary alpha audit
    raw = Image.new("RGBA", (canvas.w, canvas.h))
    for y in range(canvas.h):
        for x in range(canvas.w):
            r, g, b, a = canvas.px[y][x]
            assert a in (0, 255), f"Soft alpha at ({x},{y}): {a}"
            if a == 255:
                assert (r, g, b) in VALID_RGB, f"Off-palette pixel at ({x},{y}): {(r,g,b)}"
            raw.putpixel((x, y), (r, g, b, a))

    ico_path = ROOT / "assets" / "app_icon.ico"
    build_multi_size_ico(raw, [16, 32, 48, 64, 128, 256], ico_path)

    prev_path = ROOT / "preview" / "app_icon_preview.png"
    prev_path.parent.mkdir(parents=True, exist_ok=True)
    raw.resize((256, 256), Image.Resampling.NEAREST).save(prev_path)
    print(f"Generated {ico_path} ({ico_path.stat().st_size} bytes) and {prev_path}")


if __name__ == "__main__":
    main()
