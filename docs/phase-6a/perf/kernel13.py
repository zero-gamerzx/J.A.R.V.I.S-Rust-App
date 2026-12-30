from pathlib import Path
import csv
import statistics as st

here = Path(__file__).resolve().parent
data = here.parents[1] / "phase-5"
def read(file):
    with file.open(encoding="utf-8-sig") as f:
        return list(csv.DictReader(f))

for case in ("create", "present"):
    rows = read(here / "dxgi13" / (case+".csv"))
    released = [int(r["local"])+int(r["nonlocal"]) for r in rows if r["stage"]=="released"]
    assert len(released)==7 and max(released)==min(released)
    assert rows[-1]["stage"]=="destroyed" and int(rows[-1]["local"])+int(rows[-1]["nonlocal"])==0
    print(case, "released bytes", released[0], "destroyed 0")
trial = data/"kernel13-vulkan"
rows = read(trial/"stability.csv")
assert float(rows[-1]["seconds"])>=1800
assert all(int(r["cycle"])==i for i,r in enumerate(rows,1))
print("cycles",len(rows),"seconds",rows[-1]["seconds"])
for field in ("gpu_committed","gpu_usage","gpu_shared","private_bytes","handles"):
    v=[int(r[field]) for r in rows]
    if field in ("gpu_committed","gpu_usage"):
        assert min(v)>0 and max(v)-v[0]<=512*1024**2
    print(field,"first last min max",v[0],v[-1],min(v),max(v),"medians",*[st.median(int(r[field]) for r in rows if i<float(r["seconds"])<=i+300) for i in range(0,1800,300)])
events=(trial/"events.txt").read_text().splitlines()
for tag in ("cycle-resize","cycle-restore","cycle-overlay","rapid","burst"):
    print(tag,sum(e.startswith(tag+" ") for e in events))
