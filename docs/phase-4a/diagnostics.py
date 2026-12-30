from pathlib import Path
import csv
import numpy as np
root=Path(__file__).resolve().parent
base=root/"confirmed/dx12-wide-no_vsync-paced"
trace=np.loadtxt(base.with_suffix(".csv"),skiprows=1)
dt=np.diff(trace)
assert trace[0]>=3000 and abs(trace[-1]-63000)<150 and min(dt)>0
with Path(str(base)+"-resources.csv").open() as stream:
    samples=list(csv.DictReader(stream))
assert len(samples)>=6 and all((s["minimized"],s["width"],s["height"])==("False","1920","1032") for s in samples)
pages=Path(str(base)+"-pages.txt").read_text()
assert all(f" | {name} | " in pages for name in ["TASK MANAGER","Apps","NOTES","GALLERY","PHONE","SETTINGS"])
print("DX12 final",len(trace),"callbacks p95 %.3f worst %.3f in budget %.3f%% over50 %d"%
      (np.percentile(dt,95,method="inverted_cdf"),dt.max(),100*np.mean(dt<=1100/75),sum(dt>50)))
checks=(root/"verified.txt").read_text().splitlines()
assert len(checks)==44 and all(" verified in " in item for item in checks)
print("44 final keyboard checks")
