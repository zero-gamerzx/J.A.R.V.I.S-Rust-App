from pathlib import Path
from statistics import mean
from PIL import Image, ImageChops

here = Path(__file__).resolve().parent
for job in ["visual", "scaled"]:
    src = here / (job + "31.py")
    code = (
        src.read_text(encoding="utf8")
        .replace("31", "128")
        .replace("revision 20", "native parity 128")
    )
    exec(compile(code, str(src), "exec"), {"__file__": str(src)})


def scores(tag):
    return {
        r.split("|")[1].strip(): float(r.split("|")[4])
        for r in (here / f"visual{tag}.md").read_text(encoding="utf8").splitlines()[6:]
    }


a, b = scores(121), scores(128)
assert len(a) == len(b) == 29 and a.keys() == b.keys()
print(f"29 screens mean error: pilot121={mean(a.values()):.3f} pilot128={mean(b.values()):.3f}")
for n in a:
    if a[n] != b[n]:
        print(f"diff {n}: {a[n]:.3f} -> {b[n]:.3f}")
root = here.parents[1] / "phase-5"
changed = 0
for p in sorted((root / "pilot128").glob("*.png")):
    old = root / "pilot121" / p.name
    if p.read_bytes() == old.read_bytes():
        continue
    with Image.open(p) as x, Image.open(old) as y:
        box = ImageChops.difference(x.convert("RGB"), y.convert("RGB")).getbbox()
        if box:
            changed += 1
            print(f"bbox {p.name}: {box}")
print(f"Total changed RGB PNGs vs pilot121: {changed}/522")
