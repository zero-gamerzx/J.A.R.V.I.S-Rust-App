"""Compare size histograms at settled checkpoints, without reading block contents."""
import csv
from pathlib import Path
import sys

for log in sys.argv[1:]:
    lines=Path(log).read_text(encoding='utf8').splitlines()
    folder=Path(next(x.removeprefix("Samples ") for x in lines if x.startswith("Samples ")))
    points=[x.split()[2].split(',')[0] for x in lines if x.startswith(('idle ', 'resize '))]
    if len(points)!=4 or len(set(points))!=4:
        raise ValueError(f"Expected idle and three distinct resize samples in {log}")
    counts={}
    with (folder/'heap.csv').open() as f:
        for row in csv.DictReader(f):
            if row['elapsed_s'] in points:
                sample=counts.setdefault(row['elapsed_s'],{})
                sample[int(row['bytes'])]=int(row['count'])
    blocks=[counts[t].get(87,0) for t in points]
    print(Path(log).name,'87-byte counts',blocks,'added per 300 resizes',[b-a for a,b in zip(blocks,blocks[1:])])
    with Path(log).with_suffix('.csv').open('w',newline='') as f:
        out=csv.writer(f)
        out.writerow(['size_bytes','idle','300 resizes','600 resizes','900 resizes'])
        for size in sorted({n for sample in counts.values() for n in sample}):
            out.writerow([size]+[counts[t].get(size,0) for t in points])
