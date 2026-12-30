import sys
from pathlib import Path
from PIL import Image,ImageChops
root=Path(__file__).resolve().parents[2]/"phase-5"
files=sorted((root/sys.argv[1]).glob("fixture-*.png"))
reference=root/"pilot3-visual"
expected={f.name for f in reference.glob("fixture-*.png")}
if len(expected)!=87 or {f.name for f in files}!=expected:
    raise SystemExit("Incomplete visual fixture set")
changed=[]
for f in files:
    with Image.open(f) as current, Image.open(root/"pilot3-visual"/f.name) as old:
        if current.size!=old.size: raise SystemExit(f"Size changed: {f.name}")
        diff=ImageChops.difference(current.convert("RGBA"),old.convert("RGBA"))
        if any(b[1] for b in diff.getextrema()):
            changed.append((f.name,diff.getextrema()))
print(len(files),"pairs",len(changed),"changed")
for row in changed: print(*row)


if changed:
    raise SystemExit(1)
