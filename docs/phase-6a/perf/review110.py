from pathlib import Path
from statistics import mean
from PIL import Image, ImageChops
import sys
here=Path(__file__).resolve().parent
for job in ["visual","scaled"]:
    src=here/(job+"31.py")
    code=src.read_text(encoding="utf8").replace("31","110").replace("revision 20","revision 30")
    exec(compile(code,str(src),"exec"),{"__file__":str(src)})
def scores(tag):
    return {r.split("|")[1].strip():float(r.split("|")[4]) for r in (here/f"visual{tag}.md").read_text(encoding="utf8").splitlines()[6:]}
a,b=scores(101),scores(110)
assert len(a)==len(b)==29 and a.keys()==b.keys()
print("29 screens",mean(a.values()),mean(b.values()))
for n in a:
    if a[n]!=b[n]: print(n,a[n],b[n])
root=here.parents[1]/"phase-5"
for p in sorted((root/"pilot110").glob("*.png")):
    old=root/"pilot101"/p.name
    if p.read_bytes()==old.read_bytes(): continue
    with Image.open(p) as x,Image.open(old) as y:
        box=ImageChops.difference(x.convert("RGB"),y.convert("RGB")).getbbox()
        if box: print(p.name,box)
