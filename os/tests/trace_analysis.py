"""Host tests for trace validation and metrics."""

import importlib.util
import sys
from pathlib import Path
import tempfile
import unittest

tool = Path(__file__).resolve().parents[1] / "scripts" / "analyze-trace.py"
spec = importlib.util.spec_from_file_location("analyze_trace", tool)
trace = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = trace
spec.loader.exec_module(trace)


LIFECYCLE = [
    "10 4 8 CREATE 0 3 0",
    "12 4 8 READY 0 0 0",
    "15 4 8 DISPATCH 0 3 0",
    "20 4 8 YIELD 0 0 0",
    "20 4 8 READY 0 0 0",
    "24 4 8 DISPATCH 0 8 0",
    "30 4 8 EXIT 0 7 0",
    "35 4 8 REAP 0 3 0",
]


def capture(rows=None, policy="rr", capacity=60, dropped=0, footer=True):
    rows = LIFECYCLE if rows is None else rows
    meta = (f"KTRACE BEGIN v=1 session=1 owner=3 policy={policy} hz=10 start=1 end=200 "
            f"capacity={capacity} first=1 stored={len(rows)} dropped={dropped}")
    entries = [f"KTRACE E {seq} {row}" for seq, row in enumerate(rows, 1)]
    if footer:
        entries.append(f"KTRACE END session=1 stored={len(rows)}")
    return trace.read_captures("\n".join([meta, *entries]))[0]


class Validation(unittest.TestCase):
    def test_response_uses_ready_and_switches_are_separate(self):
        status, _, timeline = trace.assess(capture())
        self.assertEqual(status, "complete")
        row = timeline.tasks[8].metrics()
        self.assertEqual(
            tuple(row[key] for key in ("response", "turnaround", "cpu", "ready_total", "ready_max")),
            (3, 20, 11, 7, 4),
        )
        self.assertEqual((row["dispatches"], row["context_switch_in"],
                          row["context_switch_out"], row["task_changes_in"]), (2, 2, 2, 1))

    def test_pid_reuse_after_reap(self):
        second = ["40 4 9 CREATE 0 3 0", "41 4 9 READY 0 0 0", "42 4 9 DISPATCH 0 8 0",
                  "43 4 9 EXIT 0 0 0", "44 4 9 REAP 0 3 0"]
        status, _, timeline = trace.assess(capture(LIFECYCLE + second))
        self.assertEqual(status, "complete")
        self.assertEqual([task.pid for task in timeline.tasks.values()], [4, 4])
        self.assertEqual(sorted(timeline.tasks), [8, 9])

    def test_premature_pid_reuse(self):
        status, errors, _ = trace.assess(capture(LIFECYCLE[:-1] + ["34 4 9 CREATE 0 3 0"]))
        self.assertEqual(status, "incomplete")
        self.assertIn("premature PID reuse", " ".join(errors))

    def test_kernel_poll_does_not_count_as_a_yield_syscall(self):
        events = LIFECYCLE.copy()
        events[3] = "20 4 8 YIELD 0 1 0"
        status, _, timeline = trace.assess(capture(events))
        self.assertEqual(status, "complete")
        row = timeline.tasks[8].metrics()
        self.assertEqual((row["yields"], row["poll_yields"]), (0, 1))

    def test_promotion_keeps_ready_interval(self):
        rows = [
            *LIFECYCLE[:3], "20 4 8 PREEMPT 0 2 0", "20 4 8 DEMOTE 1 0 0",
            "20 4 8 READY 1 0 0", "55 4 8 PROMOTE 0 1 0", "59 4 8 DISPATCH 0 8 0",
            "60 4 8 EXIT 0 0 0", "61 4 8 REAP 0 3 0",
        ]
        status, _, timeline = trace.assess(capture(rows, policy="mlfq-aging"))
        self.assertEqual(status, "complete")
        row = timeline.tasks[8].metrics()
        self.assertEqual((row["ready_max"], row["demotions"], row["promotions"]), (39, 1, 1))

    def test_single_hart_overlap(self):
        rows = LIFECYCLE[:3] + ["16 5 9 CREATE 0 8 0", "17 5 9 READY 0 0 0", "18 5 9 DISPATCH 0 8 0"]
        status, errors, _ = trace.assess(capture(rows))
        self.assertEqual(status, "incomplete")
        self.assertIn("overlap", " ".join(errors))

    def test_sequence_and_timestamp(self):
        for field, value in (("seq", 10), ("time", 1)):
            record = capture()
            setattr(record.events[1], field, value)
            status, errors, _ = trace.assess(record)
            self.assertEqual(status, "incomplete")
            self.assertIn("sequence or timestamp", " ".join(errors))

    def test_lost_rows_missing_end_or_open_lifetime(self):
        lost = capture()
        lost.events.pop()
        for record in (lost, capture(footer=False), capture(LIFECYCLE[:-1])):
            self.assertEqual(trace.assess(record)[0], "incomplete")

    def test_disabled_and_overflow_are_not_reconstructed(self):
        self.assertEqual(trace.assess(capture([], capacity=0))[0], "disabled")
        damaged = capture(LIFECYCLE[:2], capacity=2, dropped=6)
        with tempfile.TemporaryDirectory() as output:
            directory = Path(output)
            self.assertEqual(trace.export(directory, damaged, 1, None), "incomplete")
            self.assertIn("buffer overflow", (directory / "timeline.txt").read_text())
            self.assertIn("8,4,,False", (directory / "tasks.csv").read_text())

    def test_illegal_stop_reason_and_cross_session_loss(self):
        record = capture(LIFECYCLE[:3] + ["20 4 8 PREEMPT 0 3 0"])
        self.assertIn("invalid preemption cause", " ".join(trace.assess(record)[1]))
        self.assertIn("sequence gap", " ".join(trace.assess(capture(), 2)[1]))


if __name__ == "__main__":
    unittest.main()
