"""Inspect release trials without assuming every callback was presented."""
import csv, ctypes, statistics as st, time
from pathlib import Path
here=Path(__file__).resolve().parent
root=here.parents[1]/'phase-5'
def read(path):
    with path.open(encoding="utf-8-sig") as f: return list(csv.DictReader(f))
for n in (1,2,3):
    base=root/f"pilot21-repeat-{n}"/"dx12-wide-no_vsync-paced"
    t=[float(row["redraw_ms"]) for row in read(base.with_suffix(".csv"))]
    dt=[b-a for a,b in zip(t,t[1:])]
    delays=read(Path(str(base)+"-delays.csv"))
    w=[float(r["duration_ms"]) for r in delays if r["stage"]=="compositor_wait" and float(r["end_ms"])>=3000]
    print(n,len(dt),"intervals",len(Path(str(base)+"-pages.txt").read_text().splitlines()),"routes",sum(x<=1100/75 for x in dt),"in budget",sum(x>50 for x in dt),"over 50 ms. Median/max",st.median(dt),max(dt),"slow DwmFlush count/median",len(w),st.median(w) if w else None)
    print("GPU readings",sum(bool(r["gpu_3d_pct"]) for r in read(Path(str(base)+"-resources.csv"))))
flush=ctypes.windll.dwmapi.DwmFlush
with (here/"flush37.csv").open("x",newline="") as f:
    out=csv.writer(f)
    out.writerow(["trial","hresult","ms"])
    for i in range(3):
        samples=[]
        for _ in range(40):
            start=time.perf_counter()
            hr=flush()
            samples.append((time.perf_counter()-start)*1000)
            out.writerow([i,hr,samples[-1]])
            assert hr==0
        print("Independent DwmFlush",i,"median/max ms",st.median(samples),max(samples))
