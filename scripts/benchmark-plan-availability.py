#!/usr/bin/env python3
"""Measure Planning report time, peak RSS and output size on a WorkItem chain."""

import argparse
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[1]
ONTOLOGY = ROOT / "package/harness-src/resources/distribution/planning-ontology.yaml"
CATALOG = """\
catalog_version: 2
default_bundle: planning.main
bundles:
  planning.main:
    location:
      type: directory
      path: planning
"""


def make_fixture(root, length):
    root.mkdir()
    (root / "okf-catalog.yaml").write_text(CATALOG, encoding="utf-8")
    planning = root / "planning"
    increment = planning / "increments" / "chain.md"
    increment.parent.mkdir(parents=True)
    shutil.copyfile(ONTOLOGY, planning / "ontology.yaml")
    increment.write_text(
        "---\ntype: Increment\ntitle: Chain\nplanning_id: CHAIN\nstate: Planned\n---\n",
        encoding="utf-8",
    )
    tasks = increment.with_suffix("") / "tasks"
    tasks.mkdir(parents=True)
    for number in range(1, length + 1):
        previous = f"depends_on:\n- /increments/chain/tasks/CHAIN-{number - 1}-step\n"
        (tasks / f"CHAIN-{number}-step.md").write_text(
            f"---\ntype: WorkItem\ntitle: Step {number}\nplanning_id: CHAIN-{number}\n"
            "state: Planned\nparent: /increments/chain\n"
            f"{previous if number > 1 else ''}---\n",
            encoding="utf-8",
        )


def measure(command, root):
    with tempfile.TemporaryFile() as output, tempfile.TemporaryFile() as diagnostics:
        started = time.perf_counter()
        with subprocess.Popen(command, cwd=root, stdout=output, stderr=diagnostics) as process:
            _, status, usage = os.wait4(process.pid, 0)
            elapsed = time.perf_counter() - started
            process.returncode = os.waitstatus_to_exitcode(status)
            if process.returncode:
                diagnostics.seek(0)
                message = diagnostics.read().decode("utf-8", errors="replace")
                raise RuntimeError(f"{' '.join(command)} exited {process.returncode}: {message}")
        # macOS reports bytes and Linux reports KiB.
        peak_mib = usage.ru_maxrss / (1024**2 if sys.platform == "darwin" else 1024)
        return elapsed, peak_mib, os.fstat(output.fileno()).st_size


def positive(value):
    number = int(value)
    if number <= 0:
        raise argparse.ArgumentTypeError("expected a positive integer")
    return number


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "cli/target/release/centimane")
    parser.add_argument("--length", type=positive, nargs="+", default=[80, 120])
    parser.add_argument("--samples", type=positive, default=3)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    command = [str(binary), "plan", "available", "--bundle-id", "planning.main", "--json"]
    print("items  form         median seconds  median peak MiB       output bytes")
    with tempfile.TemporaryDirectory(prefix="centimane-availability-") as scratch:
        for number, length in enumerate(args.length):
            root = Path(scratch) / str(number)
            make_fixture(root, length)
            for form, flags in (
                ("full", []),
                ("compact", ["--compact"]),
                ("record", ["--record", f"CHAIN-{length}"]),
            ):
                measure(command + flags, root)
                samples = [measure(command + flags, root) for _ in range(args.samples)]
                seconds, peak, size = (statistics.median(column) for column in zip(*samples))
                print(f"{length:5}  {form:8}  {seconds:17.3f}  {peak:15.1f}  {size:17.0f}", flush=True)


if __name__ == "__main__":
    main()
