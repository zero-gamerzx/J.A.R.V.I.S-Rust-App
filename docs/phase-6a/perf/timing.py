import sys, csv
from pathlib import Path
import numpy as np
root=Path(__file__).resolve().parent
backend = "vulkan" if "--vulkan" in sys.argv else "dx12"
for trial in (t for t in sys.argv[1:] if t != "--vulkan"):
    chat=trial.startswith("chat")
    base=root/trial/"chat" if chat else root.parents[1]/"phase-5"/trial/f"{backend}-wide-no_vsync-paced"
    times=np.loadtxt(base.with_suffix(".csv"),skiprows=1)
    intervals=np.diff(times)
    pages=Path(str(base)+"-pages.txt").read_text().splitlines()
    with Path(str(base)+"-delays.csv").open() as f:
        delays=list(csv.DictReader(f))
    print(trial,len(pages),"checks",len(times),"callbacks","p95 %.3f worst %.3f in budget %.3f%% over50 %d"%(np.percentile(intervals,95),max(intervals),100*np.mean(intervals<=1100/75),sum(intervals>50)))
    print("peak at %.1f ms"%times[intervals.argmax()+1])
    for label in sorted(set(r['stage'] for r in delays)):
        values=[float(r["duration_ms"]) for r in delays if r["stage"]==label and float(r["end_ms"])>=3000]
        if values: print(" ",label,len(values),"max %.3f"%max(values))
    assert 3000<=times[0]<3200 and abs(times[-1]-63000)<150 and min(intervals)>0
    if chat:
        assert len(pages)==150
        for i,row in enumerate(pages):
            assert f" | {['Normal Chat','Code Workspace','Cowork'][i//50]} | 1000 results | page {i%50+1} | " in row
    else:
        routes=["DASHBOARD","TASK MANAGER","Apps","NOTES","GALLERY","TERMINAL","PHONE","SETTINGS","CHAT","MODULES"]
        assert len(pages)>=10 and all(" | "+routes[i%10]+" | " in row for i,row in enumerate(pages))
