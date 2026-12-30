"""Locate actual presentation stalls against Windows input timestamps."""
import csv,sys
from pathlib import Path
for trial in sys.argv[1:]:
    root=Path(__file__).resolve().parents[2]/'phase-5'/trial
    frames=[list(map(int,line.split(',')[1:])) for line in next(root.glob('*.dxgi')).read_text().splitlines() if line.startswith('frame,')]
    with next(root.glob('*-chat-actions.csv')).open(encoding='utf-8-sig') as f:
        actions=next(csv.DictReader(f))
    ms=int(actions.pop('frequency'))/1000
    events={name:int(t) for name,t in actions.items()}
    print(trial, 'milliseconds from sample', {k:round((t-events['sample'])/ms,1) for k,t in events.items()})
    for a,b in zip(frames,frames[1:]):
        if b[1]-a[1]<2 or b[-1]<events['sample']-ms*100 or a[-1]>events['modules']+ms*500:
            continue
        label=min(events,key=lambda k:abs(events[k]-a[-1]))
        print('IDs',b[0]-a[0],'refreshes',b[1]-a[1],label,'start/end',round((a[-1]-events[label])/ms,2),round((b[-1]-events[label])/ms,2))
