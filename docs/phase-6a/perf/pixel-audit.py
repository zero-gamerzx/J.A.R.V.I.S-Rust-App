"""75 Hz desktop duplication check for full-minute dashboard pixel probes."""
import csv
import math
import sys
from pathlib import Path

def check(folder):
    freq = int((folder / "frequency").read_text())
    with (folder / "display.csv").open(encoding="utf-8-sig") as f:
        frames = list(csv.DictReader(f))
    if len(frames) < 2 or freq <= 0:
        raise ValueError("missing timestamps")
    ticks = [int(r["qpc"]) for r in frames]
    counts = [int(r["accumulated"]) for r in frames]
    changed = [int(r["changed"]) for r in frames]
    gaps = [(b-a)*1000/freq for a,b in zip(ticks,ticks[1:])]
    if min(gaps) <= 0 or min(counts) < 1 or max(changed) <= 1:
        raise ValueError("require ordered pixel observations, not dirty rectangles")
    # Include every accumulated desktop frame in the denominator. Never
    # credit an interval with missing observations or unchanged pixels.
    total = max(sum(counts[1:]), math.ceil((ticks[-1]-ticks[0])*75/freq))
    good = sum(g <= 1100/75 and n == 1 and pixels > 0
               for g,n,pixels in zip(gaps,counts[1:],changed[1:]))
    duration = (ticks[-1]-ticks[0])/freq
    print(folder.name, f"{duration:.3f}s, {good}/{total} ({good/total:.3%}), longest {max(gaps):.3f} ms")
    return 59.9 <= duration <= 60.1 and good >= 0.99*total and max(gaps) <= 50

if __name__ == "__main__":
    results = [check(Path(__file__).parent / name) for name in sys.argv[1:]]
    sys.exit(0 if results and all(results) else 1)
