#!/usr/bin/env python3
"""Check LaGnome's desktop bridge against an independent JEF decoder.

    python -m pip install pillow pyembroidery==1.5.1
    cargo build --release --no-default-features --example pipeline
    python tests/verify_jef.py target/release/examples/pipeline

Use pipeline.exe on Windows. The suite uses synthetic fixtures and bundled
samples. Temporary outputs are deleted on exit. A stitch-out is still needed.
"""

import argparse
from datetime import datetime
import json
from math import cos, hypot, radians, sin
from pathlib import Path
import re
import struct
import subprocess
import tempfile

import pyembroidery as emb
from pyembroidery.EmbThreadJef import get_thread_set
from PIL import Image, ImageDraw

# JEF hoop ID and machine half-extents in 0.1 mm.
HOOPS = {"A": (3, 630, 550), "B": (2, 700, 1000), "C": (1, 250, 250)}
PROBE = {"background": True, "colors": 3, "width": 90, "cleanup": 0}
THREADS = get_thread_set()
EXTRA_FILLS = ("scallop", "honeycomb", "diamond", "ripple")
SAMPLER_FILLS = (
    "tatami", "wave", "crosshatch", "zigzag", *EXTRA_FILLS, "grain", "herringbone", "lattice", "steps"
)
SCALABLE = {"wave", "zigzag", "scallop", "honeycomb", "grain", "herringbone", "steps"}
RECTS = [
    (4, 8, 21, 20, "ff0000"),
    (95, 52, 19, 22, "ff0000"),
    (42, 24, 23, 32, "0b2f84"),
    (87, 5, 20, 13, "237336"),
]


def layer(source, thread, *, enabled=True, pause=False, stops=0):
    return dict(source=source, thread=thread, enabled=enabled, pause=pause, stops=stops)


def fixtures(root):
    # Four separated islands on a white field. Red occurs on both sides.
    data = bytearray(b"\xff\xff\xff" * (120 * 80))
    for x, y, w, h, color in RECTS:
        for row in range(y, y + h):
            start = (row * 120 + x) * 3
            data[start : start + 3 * w] = bytes.fromhex(color) * w
    islands = root / "four islands.ppm"
    islands.write_bytes(b"P6\n120 80\n255\n" + data)
    solid = root / "solid.ppm"
    solid.write_bytes(b"P6\n70 100\n255\n" + b"\x00\x00\x00" * 7000)
    return islands, solid


def check_header(data, hoop, blocks):
    offset, flag, stamp, pad, count, points, code = struct.unpack_from("<II14s2sIII", data)
    assert flag == 20 and pad == b"\0\0"
    datetime.strptime(stamp.decode("ascii"), "%Y%m%d%H%M%S")
    assert count == len(blocks) and 1 <= count <= 12
    assert offset == 116 + 8 * count and code == HOOPS[hoop][0]
    assert 0 < points <= 64000 and offset + points * 2 == len(data)
    assert data[-2:] == b"\x80\x10"
    moves = [s for block in blocks for s in block["stitches"]]
    xs, ys = [0] + [s["x"] for s in moves], [0] + [s["y"] for s in moves]
    edges = (-min(xs), -min(ys), max(xs), max(ys))
    assert struct.unpack_from("<4i", data, 36) == edges
    for i, size in enumerate([(550, 550), (250, 250), (700, 1000), (700, 1000)]):
        margins = tuple(limit - edge for limit, edge in zip(size * 2, edges))
        expected = margins if min(margins) >= 0 else (-1,) * 4
        assert struct.unpack_from("<4i", data, 52 + 16 * i) == expected
    ids = struct.unpack_from(f"<{count}I", data, 116)
    assert struct.unpack_from(f"<{count}I", data, 116 + 4 * count) == (13,) * count
    for i, (chosen, block) in enumerate(zip(ids, blocks)):
        # Zero is the pause placeholder. Consecutive repetitions alternate
        # between zero and the real thread number to force distinct sections.
        assert 1 <= block["thread"] <= 78
        if chosen == 0:
            assert i and ids[i - 1] == block["thread"]
        else:
            assert chosen == block["thread"]
            assert not i or chosen != ids[i - 1]
    return ids, points


def check_export(path, hoop, blocks):
    ids, points = check_header(path.read_bytes(), hoop, blocks)
    # Disable optional trim guessing and clipping of zero-length restarts.
    raw = emb.read_jef(str(path), settings={"trim_distance": None, "clipping": False})
    expected_threads = [THREADS[index] for index in ids if index]
    assert [t.catalog_number for t in raw.threadlist] == [t.catalog_number for t in expected_threads]
    records = iter(raw.stitches)
    _, half_x, half_y = HOOPS[hoop]
    x = y = splits = 0
    sewn, stops = [], []
    for i, block in enumerate(blocks):
        if i:
            kind = emb.COLOR_CHANGE if ids[i] else emb.STOP
            assert tuple(next(records)) == (x, y, kind)
            stops.append(len(sewn))
        assert block["stitches"][0]["jump"]
        before = len(sewn)
        for move in block["stitches"]:
            target = move["x"], move["y"]
            while True:
                u, v, command = next(records)
                assert abs(u) <= half_x and abs(v) <= half_y
                assert hypot(u - x, v - y) <= 127
                if not move["jump"]:
                    assert command == emb.STITCH and (u, v) == target
                    sewn.append((u, v))
                else:
                    assert command == emb.JUMP
                    # A split jump must approach the requested endpoint,
                    # stay in its bounding box and never add a penetration.
                    assert (u - x) * (target[0] - u) >= 0
                    assert (v - y) * (target[1] - v) >= 0
                    assert (u, v) == target or (u, v) != (x, y)
                x, y = u, v
                if (x, y) == target:
                    break
                splits += 1
        assert len(sewn) > before
    assert tuple(next(records)) == (x, y, emb.END)
    assert next(records, None) is None
    assert points == 1 + len(sewn) + 2 * (len(stops) + sum(r[2] == emb.JUMP for r in raw.stitches))

    # Double-check the default reader's interpretation after it infers trims.
    default = emb.read_jef(str(path))
    actual, boundaries = [], []
    for x, y, cmd in default.stitches:
        if cmd == emb.STITCH:
            actual.append((x, y))
        elif cmd in (emb.COLOR_CHANGE, emb.STOP):
            boundaries.append(len(actual))
    assert actual == sewn and boundaries == stops
    return sewn, stops, splits


def check_run_sheet(folder, sewn, stops):
    """Derive the printable thread sequence from the written file and decoded boundaries."""
    data = (folder / "design.JEF").read_bytes()
    count, points = struct.unpack_from("<II", data, 24)
    ids = struct.unpack_from(f"<{count}I", data, 116)
    sheet = (folder / "design.html").read_text(encoding="utf-8")
    # A zero ID marks another section of the last real spool.
    actual = [(int(start), int(spool)) for start, spool in
              re.findall(r'<tr data-start="(\d+)" data-thread="(\d+)">', sheet)]
    expected = [(start, ids[i] or ids[i - 1]) for i, start in enumerate([0, *stops])]
    assert actual == expected, (folder.name, actual, expected)
    assert f"<dt>JEF points</dt><dd>{points:,} / 64,000</dd>" in sheet
    assert f"<dt>Stitches</dt><dd>{len(sewn):,}</dd>" in sheet
    assert f"<dt>Stops</dt><dd>{len(stops)}</dd>" in sheet
    assert f"<dt>Spools</dt><dd>{len(set(ids) - {0})}</dd>" in sheet


def check_geometry(sewn, settings):
    """Map decoded points back to the original source independently of the preview."""
    angle = radians(settings.get("rotation", 0))
    scale = settings["width"] / 120
    seen = set()
    for x, y in sewn:
        u = x / 10 - settings.get("x", 0)
        v = y / 10 - settings.get("y", 0)
        a = (u * cos(angle) + v * sin(angle)) / scale
        b = (v * cos(angle) - u * sin(angle)) / scale
        a = 60 + (-a if settings.get("mirror") else a)
        b += 40
        # Allow contour rasterization and rounding to the 0.1 mm machine grid.
        tol = 0.25 / scale
        for i, (left, top, w, h, _) in enumerate(RECTS):
            if left - tol <= a <= left + w + tol and top - tol <= b <= top + h + tol:
                seen.add(i)
                break
        else:
            raise AssertionError(f"Stitch {(x, y)} falls outside all source islands")
    assert len(seen) == 4


def check_angle(sewn, angle):
    """Verify long fill segments point along the selected axis, allowing reversed rows."""
    a = radians(angle)
    runs = []
    for (x, y), (u, v) in zip(sewn, sewn[1:]):
        dx, dy = u - x, v - y
        if 19 <= hypot(dx, dy) <= 31:
            runs.append(abs(dx * sin(a) - dy * cos(a)) <= 1.5)
    assert len(runs) > 60 and sum(runs) > len(runs) * 0.9, (angle, sum(runs), len(runs))


def bounds(points):
    return tuple((min(axis), max(axis)) for axis in zip(*points))


def probe_regions(points, visible):
    """Partition decoded drops by the known untransformed 90 mm fixture."""
    groups = [[] for _ in RECTS]
    scale = PROBE["width"] / 120
    for x, y in points:
        # 0.25 mm permits trace rasterization plus JEF coordinate rounding.
        for i, (left, top, w, h, _) in enumerate(RECTS):
            dx = x / 10 - (left - 60) * scale
            dy = y / 10 - (top - 40) * scale
            if -0.25 <= dx <= w * scale + 0.25 and -0.25 <= dy <= h * scale + 0.25:
                groups[i].append((x, y))
                break
        else:
            raise AssertionError(f"Needle drop {(x, y)} falls outside all four regions")
    assert {i for i, group in enumerate(groups) if group} == set(visible)
    return groups


def verify_patterns(case, mono, outline):
    # Derive reference coordinates by sewing the same style over every region.
    # The comparison below catches settings silently ignored by either path.
    recipes, reference = {}, {}
    for style in (*SAMPLER_FILLS, "bean"):
        recipes[style] = dict(
            mode="bean" if style == "bean" else "fill",
            pattern="tatami" if style == "bean" else style,
            spacing=0.6, length=3.0, angle=23.0, underlay=False,
        )
        sewn, stops, _ = case(f"global-{style}", dict(mono, **recipes[style]), expected=[30])
        assert not stops
        reference[style] = probe_regions(sewn, range(4))
        if style == "bean":
            # A bean stitch traverses the outline with repeated backtracks.
            assert len(sewn) > 2 * len(outline)
            assert sum(p == q for p, q in zip(sewn, sewn[2:])) > len(sewn) / 4
    for i in range(4):
        assert len({frozenset(groups[i]) for groups in reference.values()}) == len(recipes)

    # Two disconnected red islands receive different fills. The remaining
    # blue and green artwork uses crosshatch and a bean outline. All four
    # regions share the same spool despite their different source colors.
    layout = [(0, 0, "wave"), (0, 1, "zigzag"), (1, 0, "crosshatch"), (2, 0, "bean")]
    zones = [dict(source=src, region=region, **recipes[style]) for src, region, style in layout]
    settings = dict(mono, mode="fill", zones=zones)
    sewn, stops, _ = case("four-zones", settings, expected=[30])
    assert not stops
    groups = probe_regions(sewn, range(4))
    for i, (_, _, style) in enumerate(layout):
        expected = set(reference[style][i])
        actual = set(groups[i])
        # Nearest-entry routing can reverse a path and change tie positions.
        assert len(actual & expected) >= 0.85 * len(actual | expected), (i, style)

    # Excluding the green region must leave the preceding three unchanged.
    subset = dict(settings, exclude=[[2, 0]])
    unpinned, stops, _ = case("three-zones", subset, expected=[30])
    assert not stops
    assert probe_regions(unpinned, range(3))[:3] == groups[:3]
    pin = len(unpinned) // 2
    paused, stops, _ = case("three-zones-pinned", dict(subset, marks=[pin]), expected=[30, 30])
    assert paused == unpinned and stops == [pin]
    probe_regions(paused, range(3))

    # Invalid or stale zone assignments cannot silently drop a pattern.
    case("duplicate-zone", dict(mono, zones=[zones[0], zones[0]]), reject="pattern")
    case("missing-zone", dict(mono, zones=[dict(zones[0], region=99)]), reject="zone")
    case("unsupported-pattern", dict(mono, zones=[dict(zones[0], pattern="none")]), reject="zone")
    case("zero-zone-spacing", dict(mono, zones=[dict(zones[0], spacing=0)]), reject="zone")

    # Each new fill is already covered at 23 degrees above. Add axis-aligned
    # and oblique cases. All decoded needle positions must stay on the artwork.
    for style in EXTRA_FILLS:
        for angle in (0, 90, 137.5):
            settings = dict(mono, **recipes[style])
            settings["angle"] = angle
            sewn, stops, _ = case(f"{style}-{angle}", settings, expected=[30])
            assert not stops
            regions = probe_regions(sewn, range(4))
            if style == "diamond":
                # The two diagonal families should both be present in JEF.
                for direction in (angle - 30, angle + 30):
                    a = radians(direction)
                    aligned = sum(
                        18 <= hypot(u - x, v - y) <= 31
                        and abs((u - x) * sin(a) - (v - y) * cos(a)) <= 1.5
                        for group in regions for (x, y), (u, v) in zip(group, group[1:])
                    )
                    assert aligned > 20, (style, direction, aligned)
            if style == "ripple":
                # Rings belong to each island, independent of the hoop center.
                for group, (left, top, w, h, _) in zip(regions, RECTS):
                    cx, cy = (left + w / 2 - 60) * 7.5, (top + h / 2 - 40) * 7.5
                    radii = [hypot(x - cx, y - cy) for x, y in group]
                    assert sum(abs(a - b) <= 2 for a, b in zip(radii, radii[1:])) > len(group) / 3

    zones = [dict(source=src, region=id_, **recipes[style])
             for (src, id_, _), style in zip(layout, EXTRA_FILLS)]
    settings = dict(mono, mode="fill", zones=zones)
    mixed, stops, _ = case("four-new-fills", settings, expected=[30])
    assert not stops
    for i, group in enumerate(probe_regions(mixed, range(4))):
        # A local fill should match its global reference more closely than
        # any other. Allow differences from changing the entry point and ties.
        actual = set(group)
        overlap = {}
        for style, groups in reference.items():
            target = set(groups[i])
            overlap[style] = len(actual & target) / len(actual | target)
        assert max(overlap, key=overlap.get) == EXTRA_FILLS[i], (i, overlap)
    pins = [len(mixed) // 3, 2 * len(mixed) // 3]
    pinned, stops, _ = case("four-new-fills-pinned", dict(settings, marks=pins))
    assert pinned == mixed and stops == pins


def verify_sampler(pipeline, case):
    # Use the bundled project's actual recipes, not test-provided styles.
    info = subprocess.run([str(pipeline), "--sampler"], input="", capture_output=True,
                          encoding="utf-8", check=True, timeout=60)
    image = json.loads(info.stdout.splitlines()[1])
    settings = image["settings"]
    assert settings["width"] == 112 and settings["colors"] == 1
    assert abs(settings["width"] * image["height"] / image["width"] - 90) < 0.1
    assert [(z["source"], z["region"], z["pattern"]) for z in settings["zones"]] == [
        (0, i, pattern) for i, pattern in enumerate(SAMPLER_FILLS)
    ]
    sewn, stops, _ = case("twelve-fill-sampler", settings, source="--sampler")
    assert not stops
    tiles = [set() for _ in SAMPLER_FILLS]
    for x, y in sewn:
        assert -560 <= x < 560 and -450 <= y < 450
        column, row = int((x + 560) // 280), int((y + 450) // 300)
        tiles[4 * row + column].add((x - 280 * column, y - 300 * row))
    # Each rounded rectangle must contain interior stitching, not just a rim.
    for i, tile in enumerate(tiles):
        assert any(abs(x + 420) < 80 and abs(y + 300) < 80 for x, y in tile), SAMPLER_FILLS[i]
    assert len({frozenset(tile) for tile in tiles}) == len(SAMPLER_FILLS)
    pin = len(sewn) // 2
    paused, stops, _ = case("sampler-pinned", dict(settings, marks=[pin]), source="--sampler")
    assert paused == sewn and stops == [pin]


def check_motif_geometry(path, width, length):
    """Compare decoded line segments to the authored cutouts independently of the preview."""
    data = path.read_bytes()
    # JEF palette IDs for the red layer, a pause, blue, then the black outline.
    assert struct.unpack_from("<4I", data, 116) == (33, 0, 76, 1)
    records = emb.read_jef(str(path), settings={"trim_distance": None, "clipping": False}).stitches
    section = 0
    x = y = 0
    # Convert tenths of a millimeter to pixels relative to the source center.
    unit = 120 / (width * 10)
    for u, v, command in records:
        if command in (emb.STOP, emb.COLOR_CHANGE):
            assert command == (emb.STOP if section == 0 else emb.COLOR_CHANGE)
            section += 1
        elif command == emb.STITCH:
            limit = min(2.5, length) if section == 3 else length
            # Each endpoint can round up to half a machine increment on each axis.
            assert 0 < hypot(u - x, v - y) <= limit * 10 + 2 ** 0.5
            a, b = x * unit, y * unit
            c, d = u * unit, v * unit
            edge = (path.parent.name, section, (a, b), (c, d))
            assert max(abs(a), abs(b), abs(c), abs(d)) <= 59, edge
            # The blue square spans [-15, 16] in each coordinate. Allow
            # one source pixel for resampling, rounding and corner fitting.
            blue = all(-16 <= value <= 17 for value in (a, b, c, d))
            if section == 2:
                assert blue, edge
            elif section == 3 and blue:
                # The border must stay out of the center of the square.
                assert max(abs((a + c) / 2), abs((b + d) / 2)) >= 13, edge
            else:
                # The red field has a transparent circular hole of radius
                # 25 px. Check the nearest point of the whole chord to the
                # origin, since a long segment can have two legal endpoints.
                dx, dy = c - a, d - b
                t = max(0, min(1, -(a * dx + b * dy) / (dx * dx + dy * dy)))
                assert hypot(a + t * dx, b + t * dy) >= 23.75, edge
                # Both side slots cover y = [-2, 2] beyond x = ±46.
                # Check the middle band away from their softened corners.
                if dy:
                    bottom, top = sorted(((-0.75 - b) / dy, (0.75 - b) / dy))
                    lo, hi = max(0, bottom), min(1, top)
                elif abs(b) <= 0.75:
                    lo, hi = 0, 1
                else:
                    lo, hi = 1, 0
                if hi >= lo:
                    assert max(abs(a + lo * dx), abs(a + hi * dx)) <= 48, edge
        x, y = u, v
    assert section == 3


def verify_motif_exports(pipeline, root, case):
    """Exercise all fills on three hoops and isolate the effect of motif size."""
    source = root / "notched ring.png"
    clear = (0, 0, 0, 0)
    image = Image.new("RGBA", (120, 120), clear)
    draw = ImageDraw.Draw(image)
    draw.rounded_rectangle((2, 2, 117, 117), radius=18, fill=(221, 29, 25, 255))
    draw.ellipse((35, 35, 84, 84), fill=clear)
    draw.rectangle((0, 58, 14, 61), fill=clear)
    draw.rectangle((104, 58, 119, 61), fill=clear)
    draw.rectangle((45, 45, 75, 75), fill=(2, 92, 198, 255))
    image.save(source)
    info = subprocess.run([str(pipeline), str(source)], input="", capture_output=True,
                          encoding="utf-8", check=True, timeout=60)
    defaults = json.loads(info.stdout.splitlines()[1])["settings"]
    assert defaults["adaptive_trace"] and defaults["precise_trace"]
    assert defaults["colors"] == 2 and not defaults["background"]
    assert defaults.get("scale", 100) == 100

    def export(name, settings):
        sewn, stops, _ = case(name, settings, source=source, expected=[33, 33, 76, 1])
        assert len(stops) == 3 and stops[0] == 12, (name, stops)
        check_motif_geometry(root / name / "design.JEF", settings["width"], settings["length"])
        return sewn, stops

    matrix = (
        # Hoop, width, motif size, angle, spacing and maximum stitch length.
        ("A", 45, 60, 0, 0.42, 1.8),
        ("B", 62, 100, 31, 0.55, 3.0),
        ("C", 38, 180, 137, 0.70, 4.8),
    )
    count = stitches = boundaries = 0
    for pattern in SAMPLER_FILLS:
        for hoop, width, scale, angle, spacing, length in matrix:
            settings = dict(defaults, hoop=hoop, width=width, angle=angle, pattern=pattern,
                            scale=scale, spacing=spacing, length=length, cleanup=0,
                            marks=[12], black_outline=True)
            sewn, stops = export(f"motif-{hoop}-{pattern}", settings)
            count += 1
            stitches += len(sewn)
            boundaries += len(stops)
            if hoop == "B":
                reference = settings
                medium = sewn, stops

        # Identical artwork, hoop, density, orientation and stitch length.
        # Moving the scale alone must affect precisely the seven supported fills.
        small, large = [export(f"resize-{pattern}-{scale}", dict(reference, scale=scale))
                        for scale in (60, 180)]
        if pattern in SCALABLE:
            assert small[0] != medium[0] != large[0] and small[0] != large[0], pattern
        else:
            assert small == medium == large, pattern

        if pattern == "herringbone":
            # Both areas inherit every field except motif size. Clearing the
            # override must follow Setup even if stale values remain in a zone.
            zones = [dict(source=i, region=0, mode="fill", pattern="tatami", angle=0,
                          length=1.5, spacing=1.2, underlay=True, scale=100, overrides=["scale"])
                     for i in range(2)]
            fixed = dict(reference, scale=180, zones=zones)
            assert export("zone-fixed-size", fixed) == medium
            linked = dict(fixed, zones=[dict(z, overrides=[]) for z in zones])
            assert export("zone-inherited-size", linked) == large
            invalid = dict(fixed, zones=[dict(zones[0], scale=181)])
            case("invalid-zone-size", invalid, source=source, reject="local stitch")
            case("invalid-global-size", dict(reference, scale=59), source=source, reject="range")
    assert count == 36 and boundaries == 108
    print(f"Hoop and motif matrix: {count} exports, {stitches:,} stitches, "
          f"{boundaries} section boundaries. Also verified 24 size-only and two zone exports.")


def run(pipeline, root):
    islands, solid = fixtures(root)
    ok = blocked = total = split_count = 0

    def case(name, settings, *, source=islands, reject=None, expected=None):
        nonlocal ok, blocked, total, split_count
        out = root / name
        out.mkdir()
        requests = [
            {"type": "slice", "id": 25, "settings": settings},
            {"type": "export", "settings": settings},
            {"type": "sheet", "settings": settings},
        ]
        proc = subprocess.run(
            [str(pipeline), str(source), str(out)],
            input="".join(json.dumps(msg) + "\n" for msg in requests),
            text=True, capture_output=True, encoding="utf-8", timeout=60,
        )
        lines = [json.loads(line) for line in proc.stdout.splitlines()]
        assert len(lines) >= 3, (name, proc.stderr)
        init, image, preview = lines[:3]
        assert init["type"] == "init" and image["type"] == "image" and preview["id"] == 25
        assert len(init["chart"]) == 78
        for i, row in enumerate(init["chart"], 1):
            assert row["id"] == i
            t = THREADS[i]
            assert int.from_bytes(bytes(row["rgb"]), "big") == t.color
            assert row["name"].endswith(t.catalog_number)
        message = preview.get("message") or preview.get("invalid")
        if reject:
            assert message and reject in message.lower(), (name, message)
            assert proc.returncode != 0 and message in proc.stderr, (name, proc.stderr)
            assert not list(out.iterdir()), f"{name} wrote a file after rejection"
            blocked += 1
            print(f"PASS {name} | rejected before writing")
            return
        assert proc.returncode == 0 and not message, (name, message, proc.stderr)
        assert preview["type"] == "plan" and [line["type"] for line in lines[3:]] == ["success"] * 2
        blocks = preview["plan"]["blocks"]
        if expected is not None:
            assert [b["thread"] for b in blocks] == expected, name
        sewn, stops, splits = check_export(out / "design.JEF", settings.get("hoop", "A"), blocks)
        check_run_sheet(out, sewn, stops)
        total += len(sewn)
        split_count += splits
        ok += 1
        print(f"PASS {name} | stitches {len(sewn)}, stops {len(stops)}, jump subdivisions {splits}")
        return sewn, stops, splits

    # Every explicit hoop choice must survive the writer, including artwork
    # small enough to fit a smaller hoop. Vary fill direction and orientation.
    for hoop, width in [("A", 98), ("B", 132), ("C", 44)]:
        for rotation, angle in [(0, 0), (90, 37.5), (180, 90), (270, 180)]:
            s = dict(PROBE, hoop=hoop, width=width, rotation=rotation, angle=angle,
                     mirror=rotation == 90, underlay=rotation == 180)
            sewn, _, splits = case(f"{hoop}-{rotation}", s, expected=[10, 12, 6])
            check_geometry(sewn, s)
            assert splits > 0
    for angle in [0, 0.01, 30, 45, 89.99, 90, 120, 179.99, 180]:
        s = dict(PROBE, mode="fill", angle=angle)
        sewn, _, _ = case(f"angle-{angle}", s)
        check_angle(sewn, angle)
    case("tiny-on-B", dict(PROBE, hoop="B", width=25, angle=75), expected=[10, 12, 6])
    case("reordered", dict(PROBE, order=[layer(2, 78), layer(0, 1), layer(1, 53)]),
         expected=[78, 1, 53])

    mono = dict(PROBE, order=[layer(i, 30) for i in range(3)])
    base, stops, _ = case("one-spool", mono, expected=[30])
    assert not stops
    reduced, stops, _ = case("auto-monochrome", dict(PROBE, colors=1))
    check_geometry(reduced, PROBE)
    assert not stops
    pins = [1, 2, 31, 57, len(base) - 1]
    marked, stops, _ = case("pinned", dict(mono, marks=pins[::-1] + [2]), expected=[30] * 6)
    assert marked == base and stops == pins
    color, natural, _ = case("natural", PROBE, expected=[10, 12, 6])
    mixed = sorted([*natural, natural[0] - 1, natural[0] + 1, natural[1] + 10])
    marked, stops, _ = case("pins-at-boundaries", dict(PROBE, marks=mixed))
    assert marked == color and stops == mixed

    layers = [layer(0, 2, stops=3), layer(1, 2, pause=True), layer(2, 12, enabled=False)]
    only_red = dict(PROBE, order=[layer(0, 2), layer(1, 2, enabled=False), layers[-1]])
    red, _, jumps = case("two-islands", only_red, expected=[2])
    assert jumps > 4
    marked, stops, _ = case("even-pauses", dict(PROBE, order=layers), expected=[2] * 5)
    assert marked[:len(red)] == red and stops == [len(red) * n // 4 for n in range(1, 5)]
    right, _, _ = case("skip-island", dict(only_red, exclude=[[0, 0]]), expected=[2])
    assert len(right) < len(red) and all(x > 0 and y > 0 for x, y in right)
    left, _, _ = case("skip-other", dict(only_red, exclude=[[0, 1]]), expected=[2])
    assert len(right) + len(left) == len(red) and all(x < 0 and y < 0 for x, y in left)

    # Outline-only positions must translate by exactly the requested offset.
    s = dict(PROBE, mode="outline")
    origin, _, _ = case("outline", s)
    translated = dict(s, x=6.5, y=-10.2)
    moved, _, _ = case("offset", translated)
    check_geometry(moved, translated)
    assert bounds(moved) == bounds([(x + 65, y - 102) for x, y in origin])
    dense = dict(hoop="B", width=140, background=False, mode="fill", length=1.0, spacing=0.48)
    near, _, _ = case("near-limit", dense, source=solid, expected=[1])
    assert 50000 < len(near) < 64000
    case("too-dense", dict(dense, spacing=0.3), source=solid, reject="64,000")
    case("twelve-sections", dict(mono, marks=list(range(1, 12))), expected=[30] * 12)
    case("too-many-sections", dict(mono, marks=list(range(1, 13))), reject="12")
    case("outside-hoop", dict(PROBE, hoop="C", width=50, x=0.1), reject="hoop")
    case("invalid-thread", dict(PROBE, order=[layer(0, 0)]), reject="thread")
    case("thread-too-high", dict(PROBE, order=[layer(0, 79)]), reject="thread")
    case("duplicate-layer", dict(PROBE, order=[layer(0, 1), layer(0, 2)]), reject="thread")
    case("invalid-zero-mark", dict(mono, marks=[0]), reject="pause")
    case("invalid-mark", dict(mono, marks=[len(base) + 1]), reject="pause")
    case("invalid-region", dict(PROBE, exclude=[[0, 20]]), reject="region")
    case("empty", dict(only_red, exclude=[[0, 0], [0, 1]]), reject="no stitches")
    verify_patterns(case, mono, origin)
    verify_sampler(pipeline, case)
    verify_motif_exports(pipeline, root, case)
    # Check that smoothing reaches the decoded needle path on actual curves.
    # '-' loads the bundled Luna moth through the desktop's sample importer.
    for mode in ("outline", "both", "bean"):
        paths = []
        for smoothing in (0, 65, 100):
            settings = dict(mode=mode, smoothing=smoothing, marks=[123])
            sewn, stops, _ = case(f"moth-{mode}-{smoothing}", settings, source="-")
            assert 123 in stops
            paths.append(sewn)
        assert paths[0] != paths[1] and paths[1] != paths[2]
    case("invalid-smoothing", dict(PROBE, smoothing=101), reject="range")
    print(f"Matched {ok} printable run sheets to their JEF point totals, spool order and section starts.")
    print(f"Verified {ok} exports, {total:,} stitches, {split_count:,} extra jump records, "
          f"{blocked} rejected exports.")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run Python without -O so assertions are active.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pipeline", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="lagnome-jef-") as directory:
        run(args.pipeline.resolve(strict=True), Path(directory))
