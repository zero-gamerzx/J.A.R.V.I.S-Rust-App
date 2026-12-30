from pathlib import Path
import csv
import numpy as np
from PIL import Image

root = Path(__file__).resolve().parent.parent / "phase-5"
pages = ["DASHBOARD", "TASK MANAGER", "Apps", "NOTES", "GALLERY", "TERMINAL", "PHONE", "SETTINGS", "CHAT", "MODULES"]
for trial,backend in [("pilot3-bench","dx12"),("pilot3-bench","vulkan"),("pilot3-repeat-1","dx12"),("pilot3-repeat-2","dx12")]:
    print(trial)
    base = root / trial / f"{backend}-wide-no_vsync-paced"
    t = np.loadtxt(base.with_suffix(".csv"), skiprows=1)
    dt = np.diff(t)
    routes = Path(str(base)+"-pages.txt").read_text().splitlines()
    with Path(str(base)+"-resources.csv").open() as f:
        rows = list(csv.DictReader(f))
    assert len(routes) >= 10 and all(" | "+pages[i%10]+" | " in s for i,s in enumerate(routes))
    assert len(rows)>=6 and all((r["minimized"],r["width"],r["height"])==("False","1920","1032") for r in rows)
    assert t[0]>=3000 and abs(t[-1]-63000)<150 and min(dt)>0
    print(backend, len(routes), "routes", len(t), "callbacks", round(dt.max(),3), "ms worst",
          round(100*np.mean(dt<=1100/75),3), "% within budget", sum(dt>50), "over 50 ms")
    print("Mean CPU and GPU 3D", *[round(np.mean([float(r[k]) for r in rows if r[k]]),2) for k in ("cpu_pct","gpu_3d_pct")])
files = sorted((root/"pilot3-visual").glob("fixture-*.png"))
assert len(files)==87
changed = 0
for f in files:
    a,b = [np.asarray(Image.open(p).convert("RGB"),dtype=np.int16) for p in (root/"fixture"/f.name, f)]
    assert a.shape==b.shape
    if not np.array_equal(a,b):
        changed+=1
        print(f.name, "mean absolute channel difference", round(np.abs(a-b).mean(),4))
print(len(files), "pairs,", changed, "changed")
for folder in ("pilot3-control","pilot3-confirm"):
    different=[]
    for f in files:
        other = root/folder/f.name
        if other.read_bytes()!=f.read_bytes() and not np.array_equal(np.asarray(Image.open(other)),np.asarray(Image.open(f))):
            different.append(f.name)
    print(folder,"differences vs installed rev3",len(different),different[:10])
