"""Puts the pictures of items.py on two sheets: python assets/items/pack.py FOLDER"""
import json
import re
import sys

from PIL import Image

folder = sys.argv[1]
source = open("assets/items/items.py", encoding="utf8").read()
layers = re.findall(r'"(\w+)": (?:\(|None)', source[source.index("LAYERS = {"):source.index("def arrowless")])
items = [n.rstrip("_") for n in re.findall(r"\w+", source.split("for f in (")[1].split(")}")[0])]

CELL, COLS = 128, 8
sheet = Image.new("RGBA", (CELL * COLS, CELL * -(-len(items) // COLS)))
places = {}
for i, name in enumerate(items):
    at = i % COLS, i // COLS
    # A little room around each, so that nothing touches its frame.
    picture = Image.open(f"{folder}/{name}.png").resize((112, 112), Image.LANCZOS)
    sheet.paste(picture, (at[0] * CELL + 8, at[1] * CELL + 8))
    places[name] = at
sheet.save("src/assets/items.webp", quality=90, method=6)
with open("src/assets/items.json", "w", newline="\n") as out:
    out.write("{\n" + ",\n".join(f'  "{n}": [{x}, {y}]' for n, (x, y) in places.items()) + "\n}\n")

hero = Image.new("RGBA", (288 * len(layers), 384))
for i, name in enumerate(layers):
    hero.paste(Image.open(f"{folder}/dummy_{name}.png"), (i * 288, 0))
hero.save("src/assets/hero.webp", quality=88, method=6)
print(len(items), "items,", len(layers), "layers:", *layers)
