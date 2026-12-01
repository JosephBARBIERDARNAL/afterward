#!/usr/bin/env python3
"""Writes src/assets/index.md, the one page of the asset browser.

Every sprite sheet is animated on the page from its own PNG with the frame
size, frames and pace the game loads it with, which an ignored test of
`src/game/assets.rs` writes out (`sheet_specs`). Props, devices, materials and
backgrounds come from their YAML catalogs, and each card says which rooms
place the asset, or which code and config name it.

Run it with `just assets`, which then serves the site (`zensical.toml`).
Needs `uv` (for PyYAML) and cargo.
"""

import html
import os
import re
import struct
import subprocess
import tempfile
from collections import defaultdict
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
A = ROOT / "src/assets"

# --- sources -----------------------------------------------------------------
with tempfile.TemporaryDirectory() as tmp:
    sheets_tsv = Path(tmp) / "sheets.tsv"
    subprocess.run(
        ["cargo", "test", "--quiet", "--bin", "afterward",
         "write_sheet_specs_for_the_asset_browser", "--", "--ignored"],
        cwd=ROOT, check=True, stdout=subprocess.DEVNULL,
        env={**os.environ, "ASSET_BROWSER_SHEETS": str(sheets_tsv)},
    )
    sheet_lines = sheets_tsv.read_text().splitlines()

sheets = []
for line in sheet_lines:
    k, p, w, h, n, fps, x, y, paced = line.split("\t")
    # How long the game shows each frame, for a clip it paces itself.
    durations = [float(d) for d in paced.split(",")] if paced else None
    sheets.append(dict(key=k, path=p, w=int(w), h=int(h), n=int(n), fps=float(fps), x=int(x), y=int(y),
                       durations=durations))
by_key = {s["key"]: s for s in sheets}

rooms = {}
for f in sorted((A / "rooms").glob("room_*.yaml")):
    rooms[int(f.stem.split("_")[1])] = yaml.safe_load(f.read_text())

code = {
    str(f.relative_to(ROOT / "src")): f.read_text()
    for f in (ROOT / "src/game").rglob("*.rs")
    if "/assets/" not in str(f) and "/tests/" not in str(f)
}
configs = {str(f.relative_to(A)): f.read_text() for f in (A / "config").glob("*.yaml")}


def rooms_where(pred):
    ids = [i for i, r in rooms.items() if pred(r)]
    if not ids:
        return "no room"
    runs, start, prev = [], ids[0], ids[0]
    for i in ids[1:] + [None]:
        if i is not None and i == prev + 1:
            prev = i
            continue
        runs.append(str(start) if start == prev else f"{start}–{prev}")
        if i is not None:
            start = prev = i
    return ("room " if len(ids) == 1 else "rooms ") + ", ".join(runs)


def used_in_code(*needles):
    hits = [
        f for f, text in code.items()
        if any(re.search(rf"\b{re.escape(n)}\b", text) for n in needles)
    ]
    hits += [f"{f}" for f, t in configs.items() if any(n in t for n in needles)]
    if not hits:
        return ""
    short = [h.removeprefix("game/") for h in sorted(set(hits))]
    return ", ".join(short[:4]) + (" …" if len(short) > 4 else "")


def items_of(room, field):
    return room.get(field) or []


# --- html pieces -------------------------------------------------------------
def scale(w, h, max_w=200, max_h=150, cap=4):
    s = min(cap, max_h / h, max_w / w)
    return int(s) if s >= 1 else round(s, 3)


paced_clips = 0


def sprite(path, w, h, n=1, fps=1.0, x=0, y=0, max_w=200, max_h=150, durations=None):
    """A sheet animated at its own pace, or showing each frame for as long
    as `durations` says when the game paces it itself."""
    global paced_clips
    s = scale(w, h, max_w, max_h)
    style = (
        f"--w:{w};--h:{h};--x:{x * w};--y:{y * h};--n:{n};--s:{s};"
        f"background-image:url('{path}');"
    )
    cls = "ab-sprite"
    keyframes = ""
    if durations:
        paced_clips += 1
        name = f"ab-paced-{paced_clips}"
        total = sum(durations)
        starts = [sum(durations[:i]) / total * 100 for i in range(len(durations))]
        steps = "".join(
            f"{start:.3f}%{{background-position-x:{-(x + i) * w}px}}" for i, start in enumerate(starts)
        )
        keyframes = f"<style>@keyframes {name}{{{steps}100%{{background-position-x:{-(x + n - 1) * w}px}}}}</style>"
        style += f"animation:{name} {total:.3f}s step-end infinite;"
    elif n > 1:
        style += f"--d:{n / fps:.3f}s;"
        cls += " ab-anim"
    return f'{keyframes}<div class="{cls}" style="{style}"></div>'


def pace(s):
    """How fast the game plays a sheet, for its caption."""
    if s["n"] == 1:
        return "still"
    if s["durations"]:
        return f"{s['n']} frames · paced by the game, {sum(s['durations']):.2f} s"
    return f"{s['n']} frames · {s['fps']:g} fps"


def card(stage, name, *lines, wide=False):
    meta = "".join(f"<small>{l}</small>" for l in lines if l)
    return (
        f'<div class="ab-card{" ab-wide" if wide else ""}">'
        f'<div class="ab-stage">{stage}</div>'
        f"<code>{html.escape(name)}</code>{meta}</div>"
    )


def grid(cards, wide=False, rows=False):
    kind = " ab-grid-rows" if rows else " ab-grid-wide" if wide else ""
    return f'<div class="ab-grid{kind}" markdown="0">\n' + "\n".join(cards) + "\n</div>\n"


def sheet_card(s, name=None, *extra):
    return card(
        sprite(s["path"], s["w"], s["h"], s["n"], s["fps"], s["x"], s["y"], durations=s["durations"]),
        name or s["key"],
        f"{s['path']} · {pace(s)}",
        *extra,
    )


out = []
w = out.append

w("""---
title: Asset browser
hide:
  - navigation
---

# Asset browser

Every asset the game draws or plays, animated as it is in game. Paths are
under `src/assets/`; *where* says which rooms place it, or which code and
config name it.

<style>
.ab-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(190px,1fr));gap:.8rem;margin:1rem 0 2rem}
.ab-grid-wide{grid-template-columns:repeat(auto-fill,minmax(330px,1fr))}
.ab-grid-rows{grid-template-columns:1fr}
.ab-grid-rows .ab-stage{flex-wrap:wrap;gap:1rem;padding:.5rem}
.ab-clip{margin:0;display:flex;flex-direction:column;align-items:center;justify-content:flex-end;gap:.2rem}
.ab-clip figcaption{font-size:.6rem;color:#fff;text-shadow:0 0 2px #000}
.ab-card{border:1px solid var(--md-default-fg-color--lightest);border-radius:6px;padding:.5rem;display:flex;flex-direction:column;gap:.2rem;font-size:.62rem;line-height:1.3;overflow-wrap:anywhere}
.ab-card code{font-size:.7rem;font-weight:700;background:none;padding:0}
.ab-card small{color:var(--md-default-fg-color--light)}
.ab-stage{min-height:170px;display:flex;align-items:flex-end;justify-content:center;border-radius:4px;margin-bottom:.3rem;overflow:hidden;
  background:repeating-conic-gradient(#0000 0 25%,#0000000d 0 50%) 0 0/16px 16px,#7d8090}
.md-grid{max-width:none!important}
.ab-sprite{width:calc(var(--w)*1px);height:calc(var(--h)*1px);zoom:var(--s);background-repeat:no-repeat;image-rendering:pixelated;
  background-position:calc(var(--x)*-1px) calc(var(--y)*-1px)}
.ab-anim{animation:ab-play var(--d) steps(var(--n)) infinite}
@keyframes ab-play{to{background-position-x:calc((var(--x) + var(--n)*var(--w))*-1px)}}
.ab-bg{position:relative;width:100%;aspect-ratio:16/9}
.ab-bg img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;image-rendering:pixelated;margin:0}
.ab-tile{width:100%;height:150px;background-size:48px;image-rendering:pixelated}
.ab-card audio{width:100%;height:32px}
.ab-font{font-size:1.6rem;color:#eee;padding:1rem;text-align:center}
</style>
""")

# --- player ------------------------------------------------------------------
w("## Player\n\nClips of `player/animations.yaml`, posed on a skeleton and rendered by `scripts/hero_concepts/q_export.py` (`just hero`).\n")
w(grid([sheet_card(s, s["key"].removeprefix("player_")) for s in sheets if s["key"].startswith("player_")]))

# --- enemies -----------------------------------------------------------------
types = yaml.safe_load((A / "enemies/enemy_types.yaml").read_text())["types"]
robots = {
    "enemy_swordsman": "blade_unit", "enemy_infantry": "rifle_unit", "enemy_destroyer": "heavy_unit",
    "enemy_dark_swordsman": "dark_blade_unit", "enemy_dark_infantry": "dark_rifle_unit",
    "enemy_dark_destroyer": "dark_heavy_unit",
}
clips = defaultdict(list)
for s in sheets:
    k = s["key"]
    owner = next((t for p, t in robots.items() if k.startswith(p + "_")), None)
    if owner is None:
        owner = max((t for t in types if k.startswith(t + "_")), key=len, default=None)
    if owner:
        prefix = next((p for p, t in robots.items() if t == owner), owner)
        clips[owner].append((k.removeprefix(prefix + "_"), s))

families = [
    ("Chapter 1 robots", lambda t, p: "type1" in p),
    ("Chapter 2 monsters (horror pack and its palettes)", lambda t, p: "horror/" in p),
    ("The Black Knight", lambda t, p: "black_knight" in p),
    ("Eye beast", lambda t, p: "eye_beast" in p),
    ("Sci-fi robots", lambda t, p: "/sci_fi/" in p),
    ("Character packs", lambda t, p: True),
]
w("## Enemies\n\nTypes of `enemies/enemy_types.yaml`: every clip of each, at the frames and pace the game plays it.\n")
placed = set()
for title, belongs in families:
    cards = []
    for t in types:
        if t in placed or not clips[t] or not belongs(t, clips[t][0][1]["path"]):
            continue
        placed.add(t)
        # Every clip side by side, each named under it with its frames and pace.
        stage = "".join(
            f'<figure class="ab-clip">'
            f'{sprite(c["path"], c["w"], c["h"], c["n"], c["fps"], c["x"], c["y"], 140, 140, c["durations"])}'
            f'<figcaption>{html.escape(name)} · {pace(c)}</figcaption></figure>'
            for name, c in clips[t]
        )
        folder = clips[t][0][1]["path"].rsplit("/", 1)[0]
        cards.append(card(
            stage, t, folder + "/",
            "where: " + rooms_where(lambda r: any(e.get("type_id") == t for e in items_of(r, "enemy_spawns"))),
            wide=True,
        ))
    if cards:
        w(f"### {title}\n")
        w(grid(cards, rows=True))

# --- effects -----------------------------------------------------------------
w("## Effects\n\nLoose effect sheets (`effects/`) and the clips `just vfx` cuts into `effects/vfx/`.\n")
fx = [s for s in sheets if s["path"].startswith("effects/")]
w(grid([
    sheet_card(s, s["key"], "where: " + (used_in_code(s["key"], s["key"].removeprefix("vfx_").removeprefix("effect_")) or "—"))
    for s in fx
]))

# --- pickups, doors, ui ------------------------------------------------------
w("## Pickups, doors and UI\n")
misc = [by_key[k] for k in ("bonus_pickup", "bonus_pickup_open", "health_pickup", "exit_door", "enemy_shield")]
cards = [sheet_card(s, s["key"], "where: " + used_in_code(s["path"])) for s in misc]
for f in sorted((A / "ui").rglob("*.png")):
    rel = str(f.relative_to(A))
    if rel in {s["path"] for s in misc}:
        continue
    iw, ih = struct.unpack(">II", f.read_bytes()[16:24])  # PNG IHDR
    cards.append(card(sprite(rel, iw, ih), f.stem, rel, "where: " + (used_in_code(rel, f.stem) or "—")))
w(grid(cards))

# --- props -------------------------------------------------------------------
props = yaml.safe_load((A / "props/props.yaml").read_text())["props"]
w("## Props\n\n`props/props.yaml`, drawn at 32 px per H.\n")
cards = []
for pid, p in props.items():
    anim = p.get("animation") or {}
    n, fps = anim.get("frames", 1), anim.get("fps", 1)
    pw, ph = p["size_px"]
    cards.append(card(
        sprite(p["sprite"], pw, ph, n, fps),
        pid.removeprefix("sci_fi_"),
        p["sprite"] + (f" · {n} frames" if n > 1 else "") + (" · solid" if p.get("solid_px") else ""),
        "where: " + rooms_where(lambda r: any(e.get("prop") == pid for e in items_of(r, "props"))),
    ))
w(grid(cards))

# --- devices -----------------------------------------------------------------
devices = yaml.safe_load((A / "devices/devices.yaml").read_text())["kinds"]
w("## Devices\n\n`devices/devices.yaml`: every look of every kind.\n")
cards = []
for kind, d in devices.items():
    where = "where: " + rooms_where(lambda r: any(e.get("kind") == kind for e in items_of(r, "devices")))
    for look, l in d["sheets"].items():
        fw, fh = l.get("frame_px", d["frame_px"])
        n = l["frames"]
        name = kind if look == "default" else f"{kind} · {look}"
        cards.append(card(
            sprite(l["sheet"], fw, fh, n, d.get("fps", 6)),
            name, l["sheet"] + (f" · {n} frames" if n > 1 else ""), where,
        ))
w(grid(cards))

# --- materials ---------------------------------------------------------------
materials = yaml.safe_load((A / "surfaces/materials.yaml").read_text())["materials"]
w("## Materials\n\n`surfaces/materials.yaml`: the tiles platforms and decorations are filled with.\n")
cards = []
for mid, m in materials.items():
    tex = m.get("texture")
    if not tex:
        continue
    used = lambda r: any(e.get("material") == mid for f in ("platforms", "decorations") for e in items_of(r, f))
    cards.append(card(
        f'<div class="ab-tile" style="background-image:url(\'{tex}\')"></div>',
        mid, tex, "where: " + rooms_where(used),
    ))
w(grid(cards))

# --- backgrounds -------------------------------------------------------------
profiles = yaml.safe_load((A / "background/background_profiles.yaml").read_text())["profiles"]
w("## Backgrounds\n\n`background/background_profiles.yaml`: each profile's sky with its layers laid over it.\n")
cards = []
for pid, p in profiles.items():
    layers = [p["backdrop"]] + [l["asset"] for l in p.get("layers", [])]
    stage = '<div class="ab-bg">' + "".join(f'<img src="{l}" alt="">' for l in layers) + "</div>"
    folder = p["backdrop"].rsplit("/", 1)[0]
    cards.append(card(
        stage, pid, f"{folder}/ · {len(layers)} images",
        "where: " + rooms_where(lambda r: pid in (r.get("background_profiles") or [])),
        wide=True,
    ))
w(grid(cards, wide=True))

# --- images the code loads itself --------------------------------------------
# Every PNG the Rust names outright and no section above shows, and the
# foreground pieces, whose paths `lighting/ambience.rs` builds from their name.
shown = "".join(out)
named = sorted({
    m for text in code.values() for m in re.findall(r'"([\w/.-]+\.png)"', text)
    if (A / m).exists() and m not in shown
})
named += [str(f.relative_to(A)) for f in sorted((A / "foreground").glob("*.png")) if str(f.relative_to(A)) not in shown]
w("## Images the code loads itself\n\nPictures loaded by name from the code rather than as a sheet: the hanging foreground pieces, the planes in the sky, the grab hook and its chain, the turret's shot.\n")
cards = []
for rel in named:
    iw, ih = struct.unpack(">II", (A / rel).read_bytes()[16:24])  # PNG IHDR
    piece = Path(rel).stem
    where = used_in_code(rel) or ("lighting moods (`foreground:` of `config/gameplay.yaml`)" if rel.startswith("foreground/") else "—")
    cards.append(card(sprite(rel, iw, ih), piece, rel, "where: " + where))
w(grid(cards))

# --- audio -------------------------------------------------------------------
gameplay_lines = (A / "config/gameplay.yaml").read_text().splitlines()


def audio_key(rel):
    for i, line in enumerate(gameplay_lines):
        if rel in line:
            m = re.match(r"\s*(\w+):", line)
            if m:
                return m.group(1)
            for prev in reversed(gameplay_lines[:i]):
                m = re.match(r"\s*(\w+):\s*$", prev)
                if m:
                    return m.group(1)
    return "—"


w("## Audio\n\nRecordings named under `audio:` of `config/gameplay.yaml`.\n")
cards = []
for f in sorted((A / "audio").rglob("*")):
    if f.suffix not in {".mp3", ".wav", ".ogg"}:
        continue
    rel = str(f.relative_to(A))
    cards.append(card(f'<audio controls preload="none" src="{rel}"></audio>', f.stem, rel, "where: " + audio_key(rel)))
w(grid(cards).replace('class="ab-stage"', 'class="ab-stage" style="min-height:0;background:none"'))

# --- fonts -------------------------------------------------------------------
fonts = sorted(f for f in (A / "fonts").rglob("*.ttf"))
faces = "".join(
    f"@font-face{{font-family:'ab-{f.stem}';src:url('{f.relative_to(A)}')}}" for f in fonts
)
w(f"## Fonts\n\n`fonts:` of `config/gameplay.yaml`.\n\n<style>{faces}</style>\n")
w(grid([
    card(f'<div class="ab-font" style="font-family:\'ab-{f.stem}\'">Aa 0123</div>', f.stem, str(f.relative_to(A)))
    for f in fonts
]))

(A / "index.md").write_text("\n".join(out))
print("wrote", A / "index.md")
