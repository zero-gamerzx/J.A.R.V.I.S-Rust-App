"""Summarize saved Phase 1 measurements. Requires NumPy and Pillow."""
import csv
import argparse
from pathlib import Path

import numpy as np
from PIL import Image

parser = argparse.ArgumentParser()
parser.add_argument("--refined", action="store_true")
parser.add_argument("--trial", help="subdirectory containing a paced run")
args = parser.parse_args()
refined = args.refined or bool(args.trial)
suffix = "-no_vsync-paced" if refined else ""

base = Path(__file__).resolve().parent
root = base / args.trial if args.trial else base
for capture in root.glob("*.png"):
    with Image.open(capture) as image:
        image.verify()

for backend in ("dx12", "vulkan"):
    for size, reference in (("compact", "default"), ("wide", "dashboard")):
        with Image.open(base.parent / "phase-0" / "reference" / (reference + ".png")) as image:
            original = np.asarray(image.convert("RGB"), dtype=int)
        with Image.open(root / f"{backend}-{size}{suffix}.png") as image:
            current = np.asarray(image.convert("RGB"), dtype=int)
        assert original.shape == current.shape, (original.shape, current.shape)
        delta = np.abs(original - current)
        print(backend, size, "mean channel error", round(delta.mean(), 2),
              "pixels with any channel error >24", round((delta.max(axis=2) > 24).mean()*100, 2), "%")
    for mode in (("no_vsync-paced",) if refined else ("vsync", "no_vsync")):
        name = backend + "-wide" + ("" if mode == "vsync" else "-" + mode)
        times = np.loadtxt(root / (name + ".csv"), skiprows=1)
        intervals = np.diff(times)
        resource_file = root / (name + "-resources.csv")
        if resource_file.exists():
            with resource_file.open() as file:
                rows = list(csv.DictReader(file))
            elapsed = np.array([float(row["elapsed_s"]) for row in rows])
            print(name, "samples", len(rows), "last elapsed s", elapsed[-1])
            if rows and "minimized" in rows[0]:
                invalid = sum((row["minimized"], row["width"], row["height"]) !=
                              ("False", "1920", "1032") for row in rows)
                print(name, "minimized or wrong size samples", invalid)
            else:
                print(name, "window state unverified")
            for metric in ("cpu_pct", "gpu_3d_pct", "working_mib", "private_mib"):
                values = np.array([float(row[metric] or "nan") for row in rows])
                valid = np.isfinite(values)
                if valid.any():
                    print(metric, "valid samples, mean, peak", valid.sum(),
                          round(values[valid].mean(), 2), values[valid].max())
                if metric.endswith("_mib") and elapsed[-1] >= 540:
                    early = values[(elapsed >= 60) & (elapsed < 120)]
                    late = values[(elapsed >= 540) & (elapsed <= 600)]
                    if early.size and late.size:
                        print(metric, "minute 2 and 10 medians",
                              round(np.median(early), 2), round(np.median(late), 2))
            print(name, "intervals over two periods at 75 Hz",
                  int((intervals > 2000/75).sum()))
        assert np.all(intervals > 0)
        if refined:
            print(name, "duration (s)", round((times[-1]-times[0])/1000,2),
                  "intervals within 1.1 periods at 75 Hz (%)", round(100*np.mean(intervals <= 1100/75),2))
        with (root / f"{backend}-input-{mode}.csv").open() as file:
            samples = [float(row["ms"]) for row in csv.DictReader(file)]
        assert len(samples) == 20
        print(name, "redraws/sec, p95 ms, max ms, gaps over 50 ms, input p95 ms",
              round(1000 / intervals.mean(), 2),
              round(np.percentile(intervals, 95, method="inverted_cdf"), 2),
              round(intervals.max(), 2), int((intervals > 50).sum()),
              round(np.percentile(samples, 95, method="inverted_cdf"), 2))
