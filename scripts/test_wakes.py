"""Recount the selected real-time journals without running a model or advancing a clock."""
import csv
import hashlib
import json
import unittest
from collections import Counter
from datetime import datetime, timedelta
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"


def rows(name):
    with (DOCS / name).open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def utc(value):
    return datetime.strptime(value, "%Y-%m-%dT%H:%M:%SZ")


class WakesTest(unittest.TestCase):
    def test_same_steps_as_the_original_windows(self):
        def entry(run, row):
            return (run, int(row["step"]), row["utc"], row["action"] or "",
                    row.get("result") or row["outcome"])

        original = [entry(r["run"], r) for r in rows("methods.csv")]
        pair = json.loads((DOCS / "pause.json").read_bytes())
        original.extend(entry("pair", r) for r in pair["turns"] + pair["following"])
        # The first three entries of note are inherited from pair.
        original.extend(entry("note", r) for r in rows("note-clock.csv") if int(r["step"]) > 3)
        original.extend(entry(r["journal"], r) for r in rows("returns.csv"))
        original.extend(entry("after-" + r["inherited_through"], r) for r in rows("fork-points.csv"))
        wakes = rows("wakes.csv")
        self.assertCountEqual([entry(r["run"], r) for r in wakes], original)
        self.assertEqual(len({r["entry_sha256"] for r in wakes}), 137)
        for r in wakes:
            self.assertRegex(r["entry_sha256"], r"^[0-9a-f]{64}$")
        self.assertEqual(Counter(r["result"] for r in wakes), {
            "not_recalled": 48, "found": 30, "failed": 26, "written": 20,
            "recalled": 7, "rested": 5, "read": 1,
        })

    def test_journal_lines_in_the_public_sample(self):
        digests = {(r["run"], int(r["step"])): r["entry_sha256"] for r in rows("wakes.csv")}
        room = json.loads((DOCS / "missed-phrase.json").read_bytes())["room"]
        for turn in room:
            line = json.dumps(turn, ensure_ascii=False, separators=(",", ":")).encode()
            self.assertEqual(digests["room", turn["step"]], hashlib.sha256(line).hexdigest())
        # The final six entries of the bundled room-25 sample came from the offline fork.
        for line in (DOCS / "room-20-25.jsonl").read_bytes().splitlines():
            self.assertEqual(digests["dark", json.loads(line)["step"]], hashlib.sha256(line).hexdigest())

    def test_what_woke_each_turn(self):
        previous = {}
        causes, alarms, late, same_minutes = Counter(), Counter(), [], Counter()
        for r in rows("wakes.csv"):
            run, step, at = r["run"], int(r["step"]), utc(r["utc"])
            minutes = int(r["requested_minutes"]) if r["requested_minutes"] else None
            if run not in previous:
                cause = "birth" if step == 1 else "fork"
            else:
                last, started, alarm, source, requested = previous[run]
                self.assertEqual(step, last + 1)
                self.assertGreaterEqual(at, alarm)
                cause = "day" if at.date() != started.date() else "due"
                alarms[cause, source] += 1
                if at > alarm:
                    late.append(int((at - alarm).total_seconds()))
                if requested and at == started + timedelta(minutes=requested):
                    same_minutes[source] += 1
            self.assertEqual(r["cause"], cause)
            causes[cause] += 1

            # Reconstruct the historical alarm. The failure rule has since changed.
            if r["result"] == "failed":
                source, delay = "failure", 60
            elif r["attention"] == "rest":
                self.assertEqual((r["result"], r["action"], minutes), ("rested", "", None))
                source, delay = "first model", 360
            else:
                source, delay = "plan", minutes
            midnight = at.replace(hour=0, minute=0, second=0) + timedelta(days=1)
            alarm = min(at + timedelta(minutes=delay), midnight)
            self.assertEqual(utc(r["alarm_utc"]), alarm)
            previous[run] = step, at, alarm, source, minutes

        self.assertEqual(causes, {"birth": 4, "fork": 9, "day": 7, "due": 117})
        self.assertEqual(alarms, {
            ("due", "plan"): 91, ("due", "failure"): 25, ("due", "first model"): 1,
            ("day", "plan"): 5, ("day", "failure"): 1, ("day", "first model"): 1,
        })
        self.assertEqual(sorted(late), [15, 21, 26, 75, 296, 977])
        self.assertEqual(same_minutes, {"plan": 90, "failure": 7})


if __name__ == "__main__":
    unittest.main()
