"""Compare full five-minute windows. Retain cycle position to identify burst spikes."""
from pathlib import Path
from statistics import median
import csv,sys
root=Path(__file__).resolve().parents[2]/'phase-5'
for trial in sys.argv[1:]:
    with (root/trial/'stability.csv').open(encoding='utf-8-sig') as f:
        rows=list(csv.DictReader(f))
    t=[float(r['seconds']) for r in rows]
    assert all(int(r['cycle'])==n for n,r in enumerate(rows,1))
    assert all(y>x for x,y in zip(t,t[1:]))
    assert all(int(r['gpu_shared'])>0 for r in rows)
    print(trial,len(rows),t[-1],"s, longest sample interval",round(max(y-x for x,y in zip(t,t[1:])),3))
    for key in ['private_bytes','gpu_shared','handles','gpu_committed','gpu_usage']:
        if not rows[0][key]:continue
        unit=1 if key=='handles' else 2**20
        v=[int(r[key])/unit for r in rows]
        m=[median(a for a,s in zip(v,t) if i<s<=i+300) for i in range(0,int(t[-1]//300)*300,300)]
        if m: print(key,'medians',*[round(x,3) for x in m],'delta',round(m[-1]-m[0],3),'peak',round(max(v),3))
    print('private MiB by cycle mod 5',*[round(median(int(r['private_bytes'])/2**20 for r in rows if int(r['cycle'])%5==i),3) for i in range(5)])
