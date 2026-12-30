"""Measure actual uploaded animation times separately from window redraws."""
from pathlib import Path
import sys
import numpy as np

here=Path(__file__).resolve().parent
backend = "vulkan" if "--vulkan" in sys.argv else "dx12"
for trial in (t for t in sys.argv[1:] if t != "--vulkan"):
    chat=trial.startswith("chat")
    base=here/trial/"chat" if chat else here.parents[1]/"phase-5"/trial/f"{backend}-wide-no_vsync-paced"
    t=np.loadtxt(str(base)+"-backdrop.csv",skiprows=1)
    t=t[(t>3000)&(t<63000)]
    dt=np.diff(t)
    print(trial, len(t),"background uploads", sum(dt<=0),"repeated or reversed timestamps")
    if chat:
        print("p95 %.3f ms max %.3f ms, %.3f%% within budget"%(np.percentile(dt,95),dt.max(),np.mean(dt<=1100/75)*100))
        assert len(t)>4200 and np.all(dt>0)
