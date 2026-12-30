from pathlib import Path
import csv
import numpy as np

root=Path(__file__).resolve().parent
for backend in ("dx12","vulkan"):
    for run in range(1,4):
        base=root/f"timing-{run}"/f"{backend}-wide-no_vsync-paced"
        times=np.loadtxt(base.with_suffix(".csv"),skiprows=1)
        intervals=np.diff(times)
        assert times[0]>=3000 and abs(times[-1]-63000)<150 and np.all(intervals>0)
        with Path(str(base)+"-resources.csv").open() as file:
            rows=list(csv.DictReader(file))
        assert rows and all((r["minimized"],r["width"],r["height"])==("False","1920","1032") for r in rows)
        print(backend,run,"Hz %.2f p95 %.3f worst %.3f within %.3f%% over50 %d" %
              (1000/intervals.mean(),np.percentile(intervals,95,method="inverted_cdf"),max(intervals),100*np.mean(intervals<=1100/75),sum(intervals>50)))
        for key in ("cpu_pct","gpu_3d_pct","working_mib","private_mib"):
            samples=[float(r[key]) for r in rows if r[key]]
            print(key,round(float(np.mean(samples)),2),len(samples),end="  ")
        print()
    with (root/("input-"+backend)/"input.csv").open() as f:
        inputs=list(csv.DictReader(f))
    for action in ("tab","home","open","close","mini","restore"):
        values=[float(r["ms"]) for r in inputs if r["action"]==action]
        assert len(values)==20
        print(backend,action,"p95 %.2f max %.2f" % (np.percentile(values,95,method="inverted_cdf"),max(values)))
