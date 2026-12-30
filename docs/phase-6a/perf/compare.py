"""Compare matched diagnostic runs using the project chart template."""
import csv
import json
from pathlib import Path
from statistics import median
here = Path(__file__).resolve().parent
root = here.parents[1] / 'phase-5'

def read(path):
    with path.open(encoding='utf-8-sig') as f:
        return list(csv.DictReader(f))

data = {}
for name, key in [('heap-dx','soak'),('heap-fixed','final-soak')]:
    rows = read(root / name / 'stability.csv')
    assert [int(r['cycle']) for r in rows] == list(range(1,len(rows)+1))
    assert float(rows[-1]['seconds']) >= 1800
    print(name,len(rows),'cycles',rows[-1]['seconds'],'seconds')
    events = (root/name/'events.txt').read_text().splitlines()
    for kind in ['cycle-resize','cycle-overlay','cycle-restore','rapid','burst']:
        print(kind,sum(line.startswith(kind+' ') for line in events))
    data[key] = [[float(r['seconds'])/60,int(r['private_bytes'])/2**20,int(r['gpu_shared'])/2**20,int(r['handles'])] for r in rows]
    heap = read(root/name/'reopen.stderr')
    data[key+'-heap'] = [[float(r['elapsed_s'])/60,*[int(r[k])/2**20 for k in ['rust_live_bytes','default_heap_allocated','default_heap_committed']]] for r in heap]
    for src, names in [(key,['private','gpu_shared','handles']),(key+'-heap',['rust','heap_allocated','heap_committed'])]:
        a=data[src]
        for i,label in enumerate(names,1):
            groups=[median(row[i] for row in a if start<=row[0]<start+5) for start in range(0,30,5)]
            print(label,'first/last',round(a[0][i],3),round(a[-1][i],3),'5-min medians',*[round(v,3) for v in groups])
        data[src]=[[round(v,4) for v in row] for row in a]

html=(root/'memory-template.html').read_text(encoding='utf8')
html=html.replace("k==='soak'","k.startsWith('soak')").replace("1,['allocator']);","1,['soak-heap','final-soak-heap']);draw('Allocated on Windows default heap · MiB',2,['soak-heap','final-soak-heap']);draw('Committed on Windows default heap · MiB',3,['soak-heap','final-soak-heap']);")
html=html.replace('Blue shows the earlier build. Green shows the revised release with the counting allocator.', 'Both runs use the counting allocator. Blue shows per-frame temporary uploads. Green shows reusable staging buffers.')
html=html.replace('href="soak/', 'href="../../phase-5/heap-dx/').replace('href="final-soak/', 'href="../../phase-5/heap-fixed/')
(here/'memory.html').write_text(html.replace('/*data*/{}',json.dumps(data)), encoding='utf8')
