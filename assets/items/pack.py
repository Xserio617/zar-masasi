"""Draws the items of the bag and what the hero wears: python assets/items/pack.py

things.js holds the drawings and pen.js how they are painted; Chrome turns them into pictures.
"""
import json
import pathlib
import re
import subprocess
import tempfile

from PIL import Image

CHROME = "C:/Program Files/Google/Chrome/Application/chrome.exe"
CELL, COLS = 128, 8
page = pathlib.Path("assets/items/draw.html").resolve().as_uri()


def run(query, *args):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as home:
        call = [CHROME, "--headless=new", f"--user-data-dir={home}", "--hide-scrollbars", "--allow-file-access-from-files",
                "--default-background-color=00000000", "--virtual-time-budget=20000", *args, f"{page}?{query}"]
        return subprocess.run(call, capture_output=True, check=True).stdout.decode("utf8")


def names(query):
    return re.search(r"<title>(.*?)</title>", run(query, "--dump-dom"))[1].split()


def picture(query, w, h):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        file = pathlib.Path(folder) / "p.png"
        run(query, f"--window-size={w},{h}", f"--screenshot={file}")
        return Image.open(file).convert("RGBA").crop((0, 0, w, h))


items = names("items")
rows = -(-len(items) // COLS)
big = picture("items", 256 * COLS, 256 * rows)
sheet = Image.new("RGBA", (CELL * COLS, CELL * rows))
places = {}
for i, name in enumerate(items):
    x, y = i % COLS, i // COLS
    # A little room around each, so that nothing touches its frame.
    small = big.crop((x * 256, y * 256, x * 256 + 256, y * 256 + 256)).resize((116, 116), Image.LANCZOS)
    sheet.paste(small, (x * CELL + 6, y * CELL + 6))
    places[name] = x, y
sheet.save("src/assets/items.webp", quality=92, method=6)
with open("src/assets/items.json", "w", newline="\n") as out:
    out.write("{\n" + ",\n".join(f'  "{n}": [{x}, {y}]' for n, (x, y) in places.items()) + "\n}\n")

layers = names("hero")
picture("hero", 288 * len(layers), 384).save("src/assets/hero.webp", quality=90, method=6)
print(len(items), "items,", len(layers), "layers:", *layers)
