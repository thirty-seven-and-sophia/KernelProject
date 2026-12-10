"""Check actual guest traces and summarize paired QEMU virtual elapsed time."""

import csv
import json
from pathlib import Path
from statistics import median
import sys


def summary(directory):
    return json.loads((directory / "summary.json").read_text(encoding="utf-8"))


def rows(directory, name):
    with (directory / name).open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


logs = Path(sys.argv[1])
pairs = []
causes = set()
for mode in ("rr", "mlfq", "mlfq-runtime", "mlfq-aging"):
    for run in range(1, 4 if mode == "rr" else 2):
        root = logs / f"{mode}-trace-{run}"
        complete, disabled, overflow = [root / f"capture-{index:02}" for index in (1, 2, 3)]
        good, off, lost = map(summary, (complete, disabled, overflow))
        assert (good["status"], off["status"], lost["status"]) == ("complete", "disabled", "incomplete")
        meta = good["metadata"]
        assert meta["policy"] == mode and meta["dropped"] == 0
        assert off["metadata"]["capacity"] == off["metadata"]["stored"] == 0
        assert lost["metadata"]["stored"] == lost["metadata"]["capacity"] == 12
        assert lost["metadata"]["dropped"] > 0 and lost["totals"] is None
        assert all(row["cpu"] == "" for row in rows(overflow, "tasks.csv"))
        events = rows(complete, "events.csv")
        types = {event["kind"] for event in events}
        assert {"CREATE", "READY", "DISPATCH", "PREEMPT", "YIELD", "EXIT", "REAP"} <= types
        assert ("DEMOTE" in types) == (mode != "rr")
        causes |= {(mode, event["arg0"]) for event in events if event["kind"] == "PREEMPT"}
        tasks = rows(complete, "tasks.csv")
        assert len(tasks) == 3 and len({task["pid"] for task in tasks}) == 2
        assert all(task["exit_code"] == "7" and int(task["yields"]) == 4 for task in tasks)
        assert all(task["metrics_valid"] == "True" for task in tasks)
        elapsed = 1000 * (meta["end"] - meta["start"]) / meta["hz"]
        off_meta = off["metadata"]
        off_elapsed = 1000 * (off_meta["end"] - off_meta["start"]) / off_meta["hz"]
        if mode == "rr":
            pairs.append(elapsed - off_elapsed)
        print(f"{mode} run={run} events={meta['stored']} overflow_lost={lost['metadata']['dropped']}"
              f" on_ms={elapsed:.4f} off_ms={off_elapsed:.4f} paired_ms={elapsed-off_elapsed:+.4f}")

aging = logs / "aging-promotion"
events = rows(aging, "events.csv")
assert summary(aging)["status"] == "complete"
promotions = [event for event in events if event["kind"] == "PROMOTE"]
assert promotions and all(event["level"] == "0" and event["arg0"] in ("1", "2") for event in promotions)
causes |= {("mlfq-aging-test", event["arg0"]) for event in events if event["kind"] == "PREEMPT"}
print(f"Aging pressure events={len(events)} promotions={len(promotions)} dropped=0")
priority = logs / "higher-priority"
assert summary(priority)["status"] == "complete"
events = rows(priority, "events.csv")
priority_stops = [event for event in events if event["kind"] == "PREEMPT" and event["arg0"] == "3"]
assert priority_stops, "the existing Q2/Q0 workload did not record a higher-priority preemption"
causes |= {("mlfq-test", event["arg0"]) for event in events if event["kind"] == "PREEMPT"}
print(f"Higher-priority workload events={len(events)} priority_preemptions={len(priority_stops)}")
print(f"Preemption causes (policy, code): {sorted(causes)}")
print(f"RR median paired simulated elapsed delta={median(pairs):+.4f} ms")
