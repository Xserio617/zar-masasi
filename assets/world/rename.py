"""Gives the exported world its own names. Reads the generator's map file, writes karnosea.map.

    python assets/world/rename.py <exported.map>
"""

import json
import random
import re
import sys
from pathlib import Path

OUT = Path(__file__).with_name("karnosea.map")

# State: old name, old adjectives, new name, new adjective.
STATES = [
    ("Sanchia", "Sanchian", "Varkhara", "Varkharan"),
    ("Nalania", "Nalanian", "Nalthira", "Nalthiran"),
    ("Portuzia", "Portuzian", "Ormaris", "Ormarin"),
    ("Lanogne", "Lanognian", "Elundor", "Elundori"),
    ("Tiszaság", "Tiszaságian", "Orzhag", "Orzhagi"),
    ("Tristia", "Tristian", "Mirevald", "Mirevaldi"),
    ("Philippis", "Philippisian", "Thalassor", "Thalassori"),
    ("Fortanha", "Fortanhan", "Drovanar", "Drovanari"),
    ("Kalike", "Kalikian", "Kalythra", "Kalythran"),
    ("Markkumaa", "Markkumaan", "Ihmarra", "Ihmarran"),
    ("Terra Alta", "Terra Altian", "Torumar", "Torumari"),
    ("Gonçalia", "Gonçalian", "Zhaldara", "Zhaldaran"),
    ("Platonis", "Platonisian", "Athrion", "Athrian"),
    ("Baria", "Barian", "Skarnhal", "Skarnhali"),
    ("Calia", "Calian", "Calvoreth", "Calvorethi"),
    ("Deska", "Deskian", "Kazdrun", "Kazdruni"),
    ("Deska", "Deskan", "Kazdrun", "Kazdruni"),
    ("Pitia", "Pitian", "Pyrrhane", "Pyrrhani"),
    ("Taavimaa", "Taavimaan", "Talvenor", "Talvenori"),
]
# Culture: old name, new name, beginnings, middles, endings.
CULTURES = [
    ("Wildlands", "Wildlands", "Bra Cor Dun Fen Har Mer Tor Wil", "a e o", "ford mere wick holt"),
    ("Norse", "Skarn", "Skar Hrol Vigr Tor Bjar Ulf Grim Hald", "a i u", "vik gard fell heim nes"),
    ("Astellian", "Vessari", "Ves Sar Alca Mor Zar Cael Ild Ser", "a i ae", "ria dane vel mira thas"),
    ("Portuzian", "Karnai", "Kar Vor Sel Dra Mal Oth Bel Tar Ros Ael Cor Nev Il Sar Zan", "a e o u i ai ae", "th neth mar dris lune veth ros zan dor lis rak vane"),
    ("Elladan", "Thalorn", "Thal Pyr Xan Ely Nyx Kor Phae Ther Ys Del Myr Ar", "a e y i o", "ssos ryon neia thys mene lyra dros theia kos"),
    ("Polan", "Ombrek", "Om Brez Krol Wys Gor Zel", "a o y", "brek nitz gora wen"),
    ("Rucian", "Drevin", "Drev Vol Sna Kra Mir Bor", "a o i", "grad vets nya mir"),
    ("Tallian", "Sorvani", "Sor Vel Cas Mon Fer Lum", "a o i", "vano telle zzara dell mora"),
    ("Luari", "Elunari", "Elu Lor Vae Syl Cha Mir Ber Oré Fleu", "a e i ue", "lune ndre vaux ssine loire mont riel"),
    ("Soumi", "Ihmari", "Ih Tal Kai Suo Vir Lum Hal", "a i u ei", "vaara nen lahti sto merra"),
    ("Raskan", "Kazdur", "Kaz Drun Brog Vuk Zor Gar", "a o u", "dur grod vik stan"),
    ("Vlahian", "Morvesh", "Mor Stri Dra Val Cos Bra", "a e o", "vesh goi lesh nava"),
    ("Angshire", "Wythen", "Wyth Ash Thorn Raven Oak Mist Elder", "e a", "wick hollow mere combe stead"),
    ("Vengrian", "Orzhal", "Or Zha Kel Vár Szor Tem Ish", "a e ö u", "zhal vár keth moz dyr"),
    ("Batavan", "Veldern", "Vel Hol Zuy Bra Mar Dor", "e a o", "dern recht veen dijk"),
    ("Shwazen", "Grimholt", "Grim Schar Wolf Eis Dun Alt", "e en", "holt bruck stein wald"),
    ("Romian", "Aurenic", "Aur Vesp Cal Oct Lucr Sev", "a i e", "nium tria vora ntis"),
]
FIXED = {
    "Poros Moselas": "Poros",
    "Wonder": "Karnosea",
    "Portuzianism": "Karnaism",
    "Bland Era": "Ember Era",
}
# Names that only appear inside longer ones, such as "Avacas Hot Springs".
INSIDE = (
    "Alcazab Csanád Lian Lianese Sturlism Antigone Avacas Baille Căneștian Grangen Hacos Ifalma Jászarian Klech Kronde "
    "Leigh Leira Lintal Lonto Macha Opolch Quaton Sanhalvo Sieniów Tithyra Tome Toulours Valjenik Alsian Iteian Lykian "
    "Brunland Brunish Hitchet Sowesham Arian Graindim"
).split()
KEEP = {"Neutrals", "Wildlands", "No religion"}
# Towns named like an ordinary word: renamed themselves, but the word stays in other texts.
WORDS = {"Bridge"}
TAKEN = {"boromir", "faramir", "voldemort", "valinor", "varys", "skarsnik", "corellon", "moradin"}


def names(value, found):
    if isinstance(value, dict):
        if isinstance(value.get("name"), str) and value["name"]:
            found.append((value["name"], value.get("culture")))
        for v in value.values():
            names(v, found)
    elif isinstance(value, list):
        for v in value:
            names(v, found)


def main():
    parts = Path(sys.argv[1]).read_bytes().decode("utf-8").split("\r\n")
    rng = random.Random(1317)
    new = dict(FIXED)
    for old, adjective, name, new_adjective in STATES:
        new[old], new[adjective] = name, new_adjective
    # The people that share a name with a state keep their own word for it.
    people = {old: name for old, name, *_ in CULTURES}
    used = {n.lower() for n in [*new.values(), *people.values()]}

    def make(culture):
        _, _, first, middle, last = CULTURES[culture if culture in range(len(CULTURES)) else 3]
        for _ in range(9999):
            a, b, c = (rng.choice(s.split()) for s in (first, middle, last))
            name = a + (b if a[-1] not in "aeiouéö" else "") + c
            if name.lower() not in used | TAKEN and not re.search(r"(.)\1\1", name.lower()):
                used.add(name.lower())
                return name
        raise SystemExit(f"no names left for culture {culture}")

    data = {i: json.loads(parts[i]) for i in (1, 12, 13, 14, 15, 29, 30, 32, 35, 37, 38, 42, 52, 56) if parts[i]}
    burgs = [b for b in data[15] if isinstance(b, dict) and b.get("name")]
    culture_at = {b["i"]: b["culture"] for b in burgs}
    for b in burgs:
        if b["name"] not in new:
            new[b["name"]] = make(b["culture"])
    states = {s["i"]: s.get("culture", 0) for s in data[14]}
    for p in data[30][1:]:
        if isinstance(p, dict) and p.get("name") and p["name"] not in new:
            new[p["name"]] = make(culture_at.get(p.get("burg"), states.get(p.get("state"), 3)))
    near = sorted(((b["cell"], b["culture"]) for b in burgs))
    closest = lambda cell: min(near, key=lambda n: abs(n[0] - cell))[1]
    for group, key in ((12, "firstCell"), (32, "source")):
        for f in data[group]:
            if isinstance(f, dict) and f.get("name") and f["name"] not in new:
                new[f["name"]] = make(closest(f.get(key, 0)))
    for r in data[29]:
        god = (r.get("deity") or "").split(",")[0]
        if god and god not in new:
            new[god] = make(r.get("culture", 3))
    for word in INSIDE:
        new.setdefault(word, make(len(word) % 16 + 1))
    new["Lianese"], new["Brunish"] = new["Lian"] + "i", new["Brunland"] + "i"
    new["Sturlism"] = re.sub(r"[aeiou]+$", "", new["Sturlism"]) + "ism"
    # Words the generator derived from a name, such as Oxyoalsian from Oxyoalsos.
    text = "\n".join(json.dumps(data[i], ensure_ascii=False) for i in data)
    for word in sorted(set(re.findall(r"\b[A-ZÀ-Ž][\w'-]+(?:ian|ese|an|ish|ism|ist)\b", text))):
        if word in new or word in people:
            continue
        stem = re.sub(r"(ian|ese|an|ish|ism|ist)$", "", word)
        for old in sorted(new, key=len, reverse=True):
            if len(stem) > 3 and old.startswith(stem[:-1]) and abs(len(old) - len(stem)) < 4:
                ending = "ism" if word.endswith("ism") else "i"
                new[word] = re.sub(r"[aeiou]+$", "", new[old]) + ending
                break

    table = {**people, **new}
    pattern = re.compile(
        r"(?<![\w])(" + "|".join(re.escape(k) for k in sorted(table, key=len, reverse=True) if k not in KEEP | WORDS) + r")(?![\w])"
    )

    def walk(value, key=""):
        if isinstance(value, dict):
            return {k: walk(v, k) for k, v in value.items() if k != "meaning"}
        if isinstance(value, list):
            return [walk(v, key) for v in value]
        if isinstance(value, str) and key in {"name", "fullName", "note", "deity", "origin", "legend", "era"}:
            return pattern.sub(lambda m: table[m[1]], value)
        return value

    for i, value in data.items():
        if i == 1:
            value["lore"]["name"] = "Karnosea"
            value["lore"]["calendar"].update(era="Ember Era", eraShort="EE")
        else:
            value = walk(value)
            if i in (15, 30):
                for x in value:
                    if isinstance(x, dict) and x.get("name") in WORDS:
                        x["name"] = new[x["name"]]
            if i == 13:
                for c in value:
                    c["name"] = people.get(c["name"], c["name"])
                for c, row in zip(value, CULTURES):
                    c["name"] = row[1]
        parts[i] = json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    OUT.write_bytes("\r\n".join(parts).encode("utf-8"))


main()
