import csv
from pathlib import Path
import numpy as np

root=Path(__file__).resolve().parent
pages=["TERMINAL"]
for n in range(1,4):
    for backend in ("dx12","vulkan"):
        trial="repeat-vulkan" if n==3 and backend=="vulkan" else f"tour-{n}"
        base=root/trial/f"{backend}-wide-no_vsync-paced"
        if trial=="repeat-vulkan":
            with Path(str(base)+"-window.csv").open() as f:
                samples=list(csv.DictReader(f))
            samples=[r for r in samples if 3000 <= float(r["ms"]) <= 63000]
            print("Monitored window",len(samples),"samples")
            assert samples and all((r["minimized"],r["width"],r["height"])==("False","1920","1032") for r in samples)
        t=np.loadtxt(base.with_suffix(".csv"),skiprows=1)
        dt=np.diff(t)
        with Path(str(base)+"-resources.csv").open() as f:
            rows=list(csv.DictReader(f))
        trace=Path(str(base)+"-pages.txt").read_text().splitlines()
        assert len(trace)>=6 and all((" | "+pages[0]+" | ") in s for i,s in enumerate(trace))
        assert len(rows)>=6 and all((r["minimized"],r["width"],r["height"])==("False","1920","1032") for r in rows)
        assert t[0]>=3000 and abs(t[-1]-63000)<150 and min(dt)>0
        print(backend,n,len(t),"callbacks",len(trace),"view checks",
              "Hz %.3f p95 %.3f worst %.3f in budget %.3f%% over50 %d" %
              (1000/dt.mean(),np.percentile(dt,95,method="inverted_cdf"),dt.max(),100*np.mean(dt<=1100/75),sum(dt>50)))
        print("  "," ".join("%s %.2f"%(k,np.mean([float(r[k]) for r in rows if r[k]])) for k in ["cpu_pct","gpu_3d_pct","working_mib","private_mib"]))

