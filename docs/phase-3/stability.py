from pathlib import Path
from collections import Counter
from statistics import median
import csv

root = Path(__file__).resolve().parent / "soak"
with (root / "stability.csv").open(encoding="utf-8-sig") as f:
    rows = list(csv.DictReader(f))
n = len(rows)
seconds = [float(row["seconds"]) for row in rows]
assert seconds[-1] >= 1800 and all(a < b for a,b in zip(seconds, seconds[1:]))
assert [int(row["cycle"]) for row in rows] == list(range(1,n+1))
events = Counter(line.split()[0] for line in (root / "events.txt").read_text().splitlines()
                 if line.startswith("cycle-"))
print(n, "cycles in", seconds[-1], "s", events)
for key, count in zip(("tab","home","restore","resize","overlay","back"),
                      (n,n,n,4*n,(n+4)//5,(n+4)//5)):
    assert events["cycle-"+key] == count
assert events["cycle-state"] == n
print("metric (MiB or count), first, last, delta, first25 median, last25 median, max")
for key in ("private_bytes","handles","gpu_shared","gpu_dedicated"):
    values = [int(row[key]) / (1 if key=="handles" else 2**20) for row in rows]
    print(key, *(round(v,3) for v in (values[0],values[-1],values[-1]-values[0],
                                      median(values[:25]),median(values[-25:]),max(values))))
