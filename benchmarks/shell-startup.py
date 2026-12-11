#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Compare two Antheos UI-only builds under the same offscreen renderer."""

import argparse
import csv
import json
import os
from pathlib import Path
import platform
import re
import statistics
import subprocess
import tempfile

FRAME_TIMINGS = re.compile(r"gpu init ([\d.]+) ms, first frame ([\d.]+) ms")


def capture(executable, profile, scratch):
    trace = scratch / "startup.csv"
    trace.unlink(missing_ok=True)
    environment = {
        **os.environ,
        "ANTHEOS_DATA_DIR": str(profile),
        "ANTHEOS_STARTUP_PERF": "1",
        "ANTHEOS_STARTUP_PERF_FILE": str(trace),
    }
    process = subprocess.run(
        [
            executable, "--snap", scratch / "frame.png", "--size", "1120x720",
            "--scale", "1", "--theme", "light", "--settle",
        ],
        env=environment,
        capture_output=True,
        text=True,
        timeout=60,
    )
    if process.returncode:
        raise RuntimeError(process.stderr or process.stdout)
    with trace.open(newline="") as file:
        events = {row["event"]: row for row in csv.DictReader(file)}
    frame = FRAME_TIMINGS.search(process.stderr + process.stdout)
    if not frame or "first_interactive_ui_poll" not in events:
        raise ValueError("The build did not report a complete startup trace")
    passport = events.get("passport_loading")
    return {
        "construct_state_ms": float(events["application_state_construction"]["duration_ms"]),
        "first_ui_poll_ms": float(events["first_interactive_ui_poll"]["start_ms"]),
        "gpu_init_ms": float(frame[1]),
        "first_frame_ms": float(frame[2]),
        "passport_loading_ms": float(passport["duration_ms"]) if passport else None,
    }


def compare(before, after, runs):
    builds = {"before": before, "after": after}
    samples = {label: {"fresh": [], "reopened": []} for label in builds}
    with tempfile.TemporaryDirectory(prefix="antheos-shell-bench-") as directory:
        scratch = Path(directory)
        for index in range(runs):
            # Alternate which build starts first on the same host.
            order = list(builds.items())
            if index % 2:
                order.reverse()
            for label, executable in order:
                profile = scratch / f"{label}-{index}"
                for scenario in ("fresh", "reopened"):
                    samples[label][scenario].append(capture(executable, profile, scratch))
    return samples


def summarize(samples):
    return {
        metric: round(statistics.median(values), 3)
        for metric in samples[0]
        if (values := [sample[metric] for sample in samples if sample[metric] is not None])
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--runs", type=int, default=6)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("--runs must be positive")
    before, after = args.before.resolve(), args.after.resolve()
    samples = compare(before, after, args.runs)
    report = {
        "host": platform.platform(),
        "runs_per_build_and_scenario": args.runs,
        "executable_bytes": {"before": before.stat().st_size, "after": after.stat().st_size},
        "medians": {
            label: {scenario: summarize(timings) for scenario, timings in scenarios.items()}
            for label, scenarios in samples.items()
        },
        "samples": samples,
    }
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report["medians"], indent=2))


if __name__ == "__main__":
    main()
