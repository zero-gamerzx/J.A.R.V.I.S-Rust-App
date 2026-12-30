"""Report desktop presentation changes without treating missed observations as passes."""
import csv, sys, math
from pathlib import Path
here=Path(__file__).resolve().parent
def load(path):
    with path.open(encoding='utf-8-sig') as f:
        return list(csv.DictReader(f))
def percentile(samples, q):
    return sorted(samples)[math.ceil(q*len(samples))-1]
incomplete=[]
for trial in sys.argv[1:]:
    folder=here/trial
    freq=int((folder/'frequency').read_text())
    frames=load(folder/'display.csv')
    ticks=[int(r['qpc']) for r in frames if int(r['changed'])>0]
    assert ticks and all(a<b for a,b in zip(ticks,ticks[1:]))
    if (folder/'events.csv').exists():
        events=load(folder/'events.csv')
        samples=[]
        missing=[]
        for i,event in enumerate(events):
            start=int(event['qpc'])
            deadline=start+freq*0.28
            hit=next((t for t in ticks if start<t<deadline),None)
            if hit is None:
                missing.append(i)
            else:
                samples.append(1000*(hit-start)/freq)
        print(trial,len(samples),'of',len(events),'missing',missing)
        if missing or not events:
            incomplete.append(trial)
        if samples:
            print('ms p50 %.3f p95 %.3f worst %.3f'%(percentile(samples,.5),percentile(samples,.95),max(samples)))
    else:
        gaps=[1000*(b-a)/freq for a,b in zip(ticks,ticks[1:])]
        print(trial,'seconds %.2f'%((ticks[-1]-ticks[0])/freq),'changed frames',len(ticks),'accumulated>1',sum(int(r['accumulated'])>1 for r in frames))
        print('ms p95 %.3f worst %.3f within budget %.3f%%'%(percentile(gaps,.95),max(gaps),100*sum(d<=1100/75 for d in gaps)/len(gaps)))

if incomplete:
    sys.exit("Incomplete desktop observations for " + ", ".join(incomplete))
