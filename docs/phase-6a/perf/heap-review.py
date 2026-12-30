"""Compare live Rust bytes to process heap and private commitments by complete window."""
import csv
from pathlib import Path
from statistics import median
import sys

trial = Path(__file__).resolve().parents[2] / "phase-5" / sys.argv[1]
with (trial / "stability.csv").open(encoding="utf-8-sig") as f:
    cycles = list(csv.DictReader(f))
with (trial / "reopen.stderr").open(encoding="utf-8-sig") as f:
    samples = [r for r in csv.reader(f) if r and r[0].replace(".", "", 1).isdigit()]
if float(cycles[-1]["seconds"]) < 1800 or float(samples[-1][0]) < 1800:
    raise SystemExit("Incomplete 30-minute run")
print("Each series uses its own elapsed clock. Five-minute medians in MiB.")
def report(label, points):
    groups = [[v for t,v in points if start < t <= start+300] for start in range(0,1800,300)]
    if min(map(len,groups)) < 30:
        raise ValueError("Insufficient sampling")
    values = [median(group)/2**20 for group in groups]
    print(label, *(round(x, 3) for x in values), "window 2 to 6", round(values[-1]-values[1], 3))
for i,label in enumerate(["live Rust", "heap allocated", "heap committed"], 1):
    report(label, [(float(s[0]),int(s[i])) for s in samples])
for key in ["private_bytes","gpu_shared"]:
    report(key, [(float(r["seconds"]),int(r[key])) for r in cycles])
