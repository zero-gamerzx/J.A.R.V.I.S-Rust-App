from pathlib import Path
from statistics import median
import csv
import numpy as np

root=Path(__file__).resolve().parent
def rows(path):
    with (root / path).open(encoding="utf-8-sig") as f:
        return list(csv.DictReader(f))

trial="timing-check/dx12-wide-no_vsync-paced"
trace=np.loadtxt(root/(trial+".csv"),skiprows=1)
dt=np.diff(trace)
assert np.all(dt>0)
print("DX12 retest",len(dt),"intervals, p95 %.3f, worst %.3f, within %.3f%%" %
      (np.percentile(dt,95,method="inverted_cdf"),max(dt),100*np.mean(dt<=1100/75)))
obs=[r for r in rows(trial+"-window.csv") if 3000<=int(r["ms"])<=63000]
bad=[r for r in obs if (r["minimized"],r["width"],r["height"])!=("False","1920","1032")]
print("Window observations 3-63s after launch",len(obs),"at unexpected size or minimized",len(bad),"max polling gap ms",max(np.diff([int(r["ms"]) for r in obs])))
for path in ["window-dx12","vulkan-retest"]:
    events=(root/path/"events.txt").read_text().splitlines()
    assert all(any(line.startswith(k+" ") for line in events) for k in ["expand","resume","reopen","simulated-resume"])
    print(path,"events",len(events),"detail toggles",sum(line.startswith("detail ") for line in events))
alloc=rows("allocator/stability.csv")
live=[int(r["rust_live_bytes"]) for r in rows("allocator/reopen.stderr")]
print("Diagnostic cycles",len(alloc),"seconds",alloc[-1]["seconds"],"Rust allocator samples",len(live))
for key,v,n in [("live Rust bytes",live,12),("private MiB",[int(r["private_bytes"])/2**20 for r in alloc],5)]:
    print(key,"first and last",n,"sample medians",round(median(v[:n]),3),round(median(v[-n:]),3),"max",round(max(v),3))
assert float(alloc[-1]["seconds"])>=120
