#!/usr/bin/env python3
"""Writes the asset browser's pages of what the game does not use.

Every art pack kept in `src/assets/packs/` (most of them git-ignored, so only
on the machine they were downloaded to) and every loose file of `src/assets/` the game never draws
or plays get a page each under `src/assets/unused/` (git-ignored as well: it
shows what this machine holds). They are there to browse for what could be
cut in next.

A pack that says how its sheets are cut is animated from that: PVFX Foundry's
manifests (each frame's cell and duration, both tiers) and the AW pack's
`effects.json`. Anything else is guessed: a folder of numbered frames plays
as a sequence, a strip whose name gives its frame size (`(72x32)`,
`100x100px`) or whose width is a whole number of its height plays as frames,
and the rest is shown whole.

A loose file counts as used when the main page (`index.md`, written first by
`scripts/asset_browser.py`) shows it, or the game's Rust or YAML names its
path, or the YAML gives its name as a value with its folder named too.

Run by `just assets`.
"""

import html
import json
import re
import shutil
import struct
from collections import defaultdict
from pathlib import Path
from urllib.parse import quote

ROOT = Path(__file__).resolve().parent.parent
A = ROOT / "src/assets"
OUT = A / "unused"
PACKS = A / "packs"
MEDIA = {".png", ".wav", ".ogg", ".mp3", ".ttf", ".otf"}
# The pace a sheet nothing describes is played at.
GUESSED_MS = 100
BOX = 140

STYLE = """<style>
.md-grid{max-width:none!important}
.un-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(190px,1fr));gap:.8rem;margin:1rem 0 2rem}
.un-card{border:1px solid var(--md-default-fg-color--lightest);border-radius:6px;padding:.5rem;display:flex;flex-direction:column;gap:.2rem;font-size:.62rem;line-height:1.3;overflow-wrap:anywhere}
.un-card code{font-size:.7rem;font-weight:700;background:none;padding:0}
.un-card small{color:var(--md-default-fg-color--light)}
.un-wide{grid-column:span 2}
.un-stage{min-height:150px;display:flex;flex-wrap:wrap;gap:.6rem;align-items:flex-end;justify-content:center;border-radius:4px;margin-bottom:.3rem;overflow:hidden;padding:.3rem;
  background:repeating-conic-gradient(#0000 0 25%,#0000000d 0 50%) 0 0/16px 16px,#7d8090}
.un-stage figure{margin:0;display:flex;flex-direction:column;align-items:center;gap:.15rem}
.un-stage figcaption{font-size:.55rem;color:#fff;text-shadow:0 0 2px #000}
.un-sprite{width:calc(var(--w)*1px);height:calc(var(--h)*1px);zoom:var(--s);background-repeat:no-repeat;image-rendering:pixelated}
.un-seq{position:relative;width:calc(var(--w)*1px);height:calc(var(--h)*1px);zoom:var(--s)}
.un-seq img{position:absolute;inset:0;margin:0;opacity:0;image-rendering:pixelated}
.un-still{max-width:100%;max-height:320px;image-rendering:pixelated;margin:0}
</style>
"""

animations = 0


def url(path):
    return "/" + quote(str(path.relative_to(A)))


def size(path):
    with open(path, "rb") as f:
        return struct.unpack(">II", f.read(24)[16:24])


def zoom(w, h):
    s = min(4.0, BOX / h, BOX / w)
    return int(s) if s >= 1 else round(s, 3)


def frames(path, w, h, cells, durations_ms):
    """The sheet at `path` showing each of `cells` (its top left corner, in
    pixels) for as long as `durations_ms` says, over and over."""
    global animations
    animations += 1
    name = f"un-{animations}"
    total = sum(durations_ms)
    steps, at = [], 0
    for (x, y), ms in zip(cells, durations_ms):
        steps.append(f"{at / total * 100:.3f}%{{background-position:{-x}px {-y}px}}")
        at += ms
    x, y = cells[-1]
    steps.append(f"100%{{background-position:{-x}px {-y}px}}")
    return (
        f"<style>@keyframes {name}{{{''.join(steps)}}}</style>"
        f'<div class="un-sprite" style="--w:{w};--h:{h};--s:{zoom(w, h)};'
        f"background-image:url('{url(path)}');background-position:{-cells[0][0]}px {-cells[0][1]}px;"
        f'animation:{name} {total / 1000:.3f}s step-end infinite"></div>'
    )


def sequence(paths, ms=GUESSED_MS):
    """Images shown one after the other, each for `ms`."""
    global animations
    animations += 1
    name = f"un-{animations}"
    w, h = size(paths[0])
    total = ms * len(paths)
    share = 100 / len(paths)
    images = "".join(
        f'<img loading="lazy" src="{url(p)}" alt="" '
        f'style="animation:{name} {total / 1000:.3f}s step-end {i * ms / 1000:.3f}s infinite">'
        for i, p in enumerate(paths)
    )
    return (
        f"<style>@keyframes {name}{{0%{{opacity:1}}{share:.3f}%{{opacity:0}}100%{{opacity:0}}}}</style>"
        f'<div class="un-seq" style="--w:{w};--h:{h};--s:{zoom(w, h)}">{images}</div>'
    )


def still(path):
    return f'<img class="un-still" loading="lazy" src="{url(path)}" alt="">'


def card(stage, name, *lines, wide=False):
    meta = "".join(f"<small>{line}</small>" for line in lines if line)
    return (
        f'<div class="un-card{" un-wide" if wide else ""}"><div class="un-stage">{stage}</div>'
        f"<code>{html.escape(name)}</code>{meta}</div>"
    )


def grid(cards):
    return '<div class="un-grid" markdown="0">\n' + "\n".join(cards) + "\n</div>\n"


def guessed(path):
    """A loose sheet, animated when its frames can be told, else shown whole."""
    if path.suffix.lower() in {".wav", ".ogg", ".mp3"}:
        return f'<audio controls preload="none" src="{url(path)}"></audio>', "sound"
    if path.suffix.lower() != ".png":
        return "", path.suffix[1:]
    w, h = size(path)
    # Two numbers in the name are a frame size (`(72x32)`), or, when that
    # makes frames too small to be one, the columns and rows of a grid
    # (`sprite sheet 9x12`).
    named = re.search(r"(\d+)\s*x\s*(\d+)", path.stem)
    a, b = (int(named[1]), int(named[2])) if named else (0, 0)
    fw, fh = 0, 0
    if a >= 16 and b >= 16 and w % a == 0 and h % b == 0:
        fw, fh = a, b
    elif a and b and w % a == 0 and h % b == 0:
        fw, fh = w // a, h // b
    if not (fw and fh and 1 < (w // fw) * (h // fh) <= 300):
        if w % h == 0 and w // h > 1:
            fw, fh = h, h
        elif h % w == 0 and h // w > 1:
            fw, fh = w, w
        else:
            return still(path), f"{w}×{h}, shown whole"
    cells = [(x, y) for y in range(0, h, fh) for x in range(0, w, fw)]
    stage = frames(path, fw, fh, cells, [GUESSED_MS] * len(cells))
    return (
        stage,
        f"{len(cells)} frames of {fw}×{fh} (guessed), {1000 / GUESSED_MS:g} fps",
    )


def pvfx_page(root, title):
    """Every effect of a PVFX Foundry pack, its strict tier beside its lit one."""
    pack = json.loads((root / "pack.json").read_text())
    by_category = defaultdict(list)
    for effect in pack["effects"]:
        stages = []
        for tier in ("strict", "lit"):
            art = effect["artifacts"].get(tier, {}).get("grid")
            if not art:
                continue
            manifest = json.loads((root / art["manifest"]).read_text())
            cells = [(f["sheet"]["x"], f["sheet"]["y"]) for f in manifest["frames"]]
            durations = [
                f["duration"]["numerator_ms"] / f["duration"]["denominator"]
                for f in manifest["frames"]
            ]
            w, h = (
                manifest["frames"][0]["sheet"]["width"],
                manifest["frames"][0]["sheet"]["height"],
            )
            stages.append(
                f"<figure>{frames(root / art['sheet'], w, h, cells, durations)}"
                f"<figcaption>{tier}</figcaption></figure>"
            )
        by_category[effect["category"]].append(
            card(
                "".join(stages),
                effect["name"],
                effect["id"],
                f"{effect['frames']} frames · {effect['frame_ms']} ms · {'loops' if effect.get('loop') else 'once'}",
                html.escape(effect.get("description", "")),
                wide=True,
            )
        )
    body = f"# {title}\n\n`{root.relative_to(A)}/`, version {pack['version']}: {len(pack['effects'])} effects, each in its strict tier (hard alpha, a short palette) and its lit one (soft glow), at the pace its manifest gives.\n"
    for category, cards in sorted(by_category.items()):
        body += f"\n## {category}\n\n" + grid(cards)
    return body, len(pack["effects"])


def aw_page(root):
    pack = json.loads((root / "effects.json").read_text())
    by_category = defaultdict(list)
    for effect in pack["effects"]:
        small = effect["sizes"]["Small"]
        cells = [(i * small["frame_w"], 0) for i in range(small["frames"])]
        stage = frames(
            root / small["sheet"],
            small["frame_w"],
            small["frame_h"],
            cells,
            [pack["frame_ms"]] * small["frames"],
        )
        by_category[effect["category"]].append(
            card(
                stage,
                effect["name"],
                small["sheet"],
                f"{small['frames']} frames of {small['frame_w']}×{small['frame_h']} · {pack['fps']} fps · {'loops' if effect.get('loop') else 'once'} · also Large",
            )
        )
    body = f"# AW VFX Mega Pack\n\n`{root.relative_to(A)}/`: {len(pack['effects'])} effects, each in its Small size (Large is the same at twice the size), at the pack's {pack['fps']} fps.\n"
    for category, cards in sorted(by_category.items()):
        body += f"\n## {category}\n\n" + grid(cards)
    return body, len(pack["effects"])


def generic_cards(files, base):
    """Numbered frames of a folder as a sequence each, every other file alone."""
    runs = defaultdict(list)
    alone = []
    for f in files:
        numbered = re.match(r"(.*?)(\d+)$", f.stem)
        if f.suffix.lower() == ".png" and numbered:
            runs[(f.parent, numbered[1].rstrip(" _-"))].append((int(numbered[2]), f))
        else:
            alone.append(f)
    cards = []
    for (folder, stem), members in sorted(runs.items()):
        if len(members) < 3:
            alone += [f for _, f in members]
            continue
        members.sort()
        paths = [f for _, f in members]
        w, h = size(paths[0])
        cards.append(
            (
                folder,
                card(
                    sequence(paths),
                    f"{stem or folder.name} ×{len(paths)}",
                    f"{folder.relative_to(base)}/",
                    f"{len(paths)} images of {w}×{h} · {1000 / GUESSED_MS:g} fps (guessed)",
                ),
            )
        )
    for f in alone:
        stage, note = guessed(f)
        cards.append(
            (f.parent, card(stage, f.name, f"{f.parent.relative_to(base)}/", note))
        )
    return cards


def pack_page(root):
    files = sorted(
        f
        for f in root.rglob("*")
        if f.suffix.lower() in MEDIA
        and "separated" not in str(f.relative_to(root)).lower()
    )
    by_folder = defaultdict(list)
    for folder, c in generic_cards(files, root):
        by_folder[folder.relative_to(root)].append(c)
    body = f"# {root.name}\n\n`{root.relative_to(A)}/`: its sheets and frames, cut as well as can be guessed (the copies under *Separated frames* are left out).\n"
    for folder, cards in sorted(by_folder.items(), key=lambda item: str(item[0])):
        body += f"\n## {folder if str(folder) != '.' else root.name}\n\n" + grid(cards)
    return body, len(files)


def loose_page():
    index = (A / "index.md").read_text()
    shown = {
        u.strip().lstrip("/")
        for u in re.findall(r"[\w./() -]+?\.(?:png|wav|ogg|mp3|ttf|otf)", index)
    }
    code = "\n".join(f.read_text() for f in (ROOT / "src/game").rglob("*.rs"))
    data = "\n".join(f.read_text() for f in A.rglob("*.yaml") if PACKS not in f.parents)

    def used(f):
        rel = str(f.relative_to(A))
        if rel in shown or rel in code or rel in data:
            return True
        # A name the data gives as a value (`art: cables`), its folder named
        # by the code or the data that builds the path from it.
        alone = re.search(rf":\s*{re.escape(f.stem)}\s*[,}}\]\n]", data)
        return bool(alone) and str(f.parent.relative_to(A)) + "/" in code + data

    files = sorted(
        f
        for f in A.rglob("*")
        if f.suffix.lower() in MEDIA
        and not any(p in f.parents for p in (PACKS, OUT))
        and not used(f)
    )
    by_folder = defaultdict(list)
    for folder, c in generic_cards(files, A):
        by_folder[folder.relative_to(A)].append(c)
    body = "# Loose files\n\nFiles of `src/assets/` outside the packs that the game never draws or plays: neither the main page shows them nor the game's Rust or YAML names them.\n"
    for folder, cards in sorted(by_folder.items(), key=lambda item: str(item[0])):
        body += f"\n## {folder}\n\n" + grid(cards)
    return body, len(files)


shutil.rmtree(OUT, ignore_errors=True)
OUT.mkdir()
pages = []
pages.append(("loose", "Loose files", *loose_page()))
for root in sorted(p for p in PACKS.iterdir() if p.is_dir()) if PACKS.exists() else []:
    if root.name == "pvfx_foundry":
        page = pvfx_page(root, "PVFX Foundry 1.2")
    elif root.name == "aw_vfx":
        page = aw_page(root)
    else:
        page = pack_page(root)
    pages.append((root.name, f"packs/{root.name}", *page))

listing = "\n".join(
    f"- [{title}]({slug}.md): {count}" for slug, title, _, count in pages
)
(OUT / "index.md").write_text(
    "# Unused assets\n\nWhat this machine holds that the game does not use: the art packs as they "
    "ship (most of them git-ignored) and the files of `src/assets/` nothing loads. A page each, "
    "written by `scripts/unused_assets.py`.\n\n" + listing + "\n"
)
for slug, _, body, _ in pages:
    (OUT / f"{slug}.md").write_text(STYLE + "\n" + body)
print(f"wrote {OUT} ({len(pages)} pages)")
