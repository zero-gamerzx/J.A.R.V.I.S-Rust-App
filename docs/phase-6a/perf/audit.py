"""Audit every supplied run, retaining failed runs and ambiguous DXGI intervals."""
from pathlib import Path
import csv
import sys

ROOT = Path(__file__).resolve().parents[2] / "phase-5"
ROUTES = ("DASHBOARD", "TASK MANAGER", "Apps", "NOTES", "GALLERY",
          "TERMINAL", "PHONE", "SETTINGS", "CHAT", "MODULES")


def check(base, presentation):
    issues = []
    with base.with_suffix(".csv").open() as stream:
        times = [float(row["redraw_ms"]) for row in csv.DictReader(stream)]
    gaps = [b - a for a, b in zip(times, times[1:])]
    if not gaps or not all(g > 0 for g in gaps):
        raise ValueError("missing or unordered callbacks")
    pages = base.with_name(base.name + "-pages.txt").read_text().splitlines()
    if len(pages) < len(ROUTES) or any(
        f" | {ROUTES[i % len(ROUTES)]} | " not in line for i, line in enumerate(pages)
    ):
        issues.append("incomplete route sweep")
    if not (3000 <= times[0] < 3200 and abs(times[-1] - 63000) < 150):
        issues.append("incomplete timing window")
    budget = sum(g <= 1100 / 75 for g in gaps) / len(gaps)
    print(f"{len(pages)} routes, first {times[0]:.2f} ms, callbacks {budget:.3%}, max {max(gaps):.3f} ms")
    if budget < .99 or max(gaps) > 50:
        issues.append("callback budget or long gap")
    if presentation:
        lines = base.with_suffix(".dxgi").read_text().splitlines()
        if lines and lines[0] == "error,-2005270517":
            lines = lines[1:]
        if not lines or any(not line.startswith("frame,") for line in lines):
            raise ValueError("missing frames or DXGI error")
        frames = [list(map(int, line.split(",")[1:])) for line in lines]
        frames = [f for f in frames if f[-1] >= frames[-1][-1] - 600000000]
        pairs = [(b[0]-a[0], b[1]-a[1]) for a,b in zip(frames, frames[1:])]
        span = sum(r for _, r in pairs)
        if span < 4490 or any(p <= 0 or r <= 0 for p,r in pairs) or any(f[1]!=f[2] for f in frames):
            raise ValueError("invalid DXGI span or counters")
        bound = sum(r == 1 for _,r in pairs) / span
        print(f"DXGI lower bound {bound:.3%}, max {max(r for _,r in pairs)} refreshes")
        if bound < .99:
            issues.append("presentation budget")
        for consecutive in (True, False):
            if any(r > 3 and (p == 1) == consecutive for p,r in pairs):
                issues.append("long presentation" if consecutive else "unresolved missing presentation")
    return issues


if __name__ == "__main__":
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trials", nargs="+")
    parser.add_argument("--presentation", action="store_true")
    parser.add_argument("--backend", choices=("dx12","vulkan"), default="dx12")
    parser.add_argument("--mode", choices=("vsync","no_vsync"), default="no_vsync")
    args = parser.parse_args()
    suffix = "" if args.mode == "vsync" else "-no_vsync"
    if args.presentation and args.backend != "dx12":
        parser.error("DXGI presentation traces require DX12")
    failed = False
    for trial in args.trials:
        print(trial)
        try:
            issues = check(ROOT / trial / f"{args.backend}-wide{suffix}-paced", args.presentation)
        except (OSError, ValueError, IndexError, KeyError) as exc:
            issues = [str(exc)]
        print(", ".join(issues) or "pass")
        failed |= bool(issues)
    sys.exit(int(failed))
