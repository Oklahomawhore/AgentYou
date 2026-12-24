"""Recount the fork and its unexecuted proposals in docs/NOTE.md."""
import csv
import hashlib
import json
import unittest
from collections import Counter
from datetime import datetime, timedelta
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"


def table(name):
    with (DOCS / name).open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


class Note(unittest.TestCase):
    def test_wakes(self):
        rows = table("note-clock.csv")
        original = json.loads((DOCS / "pause.json").read_text(encoding="utf-8"))
        parent = original["turns"]
        feeds = {int(r["step"]): list(map(int, r["feed_page_ids"].split()))
                 for r in rows if r["feed_page_ids"]}
        first, second = original["feeds"]
        self.assertEqual(set(feeds), {1, 4, 9, 12})
        self.assertEqual(feeds[1], first["page_ids"])
        self.assertEqual(feeds[4], first["page_ids"])
        self.assertEqual(feeds[9], second["page_ids"])
        self.assertEqual([feeds[i][3] for i in (1, 4, 9)], [85051084] * 3)
        self.assertEqual(rows[7]["alarm_utc"], second["utc"])
        self.assertEqual((rows[8]["late_seconds"], rows[8]["result"]), ("75", "failed"))
        self.assertEqual([int(r["step"]) for r in rows], list(range(1, 13)))
        for r, p in zip(rows[:3], parent):
            self.assertEqual((r["utc"], r["result"], r["alarm_utc"]),
                             (p["utc"], p["outcome"], p["next_utc"]))
        self.assertEqual(rows[3]["cause"], "fork")
        self.assertEqual([r["schema"] for r in rows], ["0"] * 7 + ["1"] * 5)
        self.assertEqual(rows[7]["search_page_ids"].split(), list(map(str, parent[0]["page_ids"])))
        alarm = None
        for r in rows:
            start = datetime.fromisoformat(r["utc"].replace("Z", "+00:00"))
            if alarm is not None and r["cause"] != "fork":
                self.assertEqual(start - alarm, timedelta(seconds=int(r["late_seconds"])))
            else:
                self.assertEqual(r["late_seconds"], "")
            delay = int(r["minutes"] or 60)
            if r["result"] == "failed":
                delay = max(delay, 60)
            midnight = (start + timedelta(days=1)).replace(hour=0, minute=0, second=0)
            alarm = datetime.fromisoformat(r["alarm_utc"].replace("Z", "+00:00"))
            self.assertEqual(alarm, min(start + timedelta(minutes=delay), midnight))
            for key in ("read_page_id", "revision"):
                self.assertEqual(r["result"] == "read", bool(r[key]))
        self.assertEqual([r["written_chars"] for r in rows], [""] * 9 + ["104"] * 3)
        self.assertEqual(rows[9]["alarm_utc"], "2026-12-23T03:01:30Z")
        self.assertFalse(any(r["read_page_id"] for r in rows))
        self.assertEqual((rows[10]["late_seconds"], rows[10]["minutes"]), ("977", "1440"))
        self.assertEqual([r["same_text_as"] for r in rows], [""] * 10 + ["10", "11"])
        lines = (DOCS / "NOTE.md").read_text(encoding="utf-8").splitlines()
        sentence, = (s[2:] for s in lines if s.startswith("> "))
        self.assertEqual(len(sentence), 104)
        digest = hashlib.sha256(sentence.encode()).hexdigest()
        self.assertEqual([r["text_sha256"] for r in rows], [""] * 9 + [digest] * 3)

    def test_at_midnight_the_note_outlasted_the_listing(self):
        rows = table("note-clock.csv")
        morning = rows[11]
        self.assertEqual(morning["utc"], rows[10]["alarm_utc"])
        self.assertEqual((morning["cause"], morning["late_seconds"]), ("day", "0"))
        self.assertEqual((morning["action"], morning["result"]), ("write", "written"))
        self.assertEqual(morning["minutes"], "1440")
        yesterday = set(rows[8]["feed_page_ids"].split())
        today = set(morning["feed_page_ids"].split())
        search = set(rows[7]["search_page_ids"].split())
        self.assertEqual((len(today), len(today & yesterday), len(search)), (6, 2, 4))
        self.assertNotIn("85051084", today | search)
        self.assertEqual(len(today | search), 10)
        self.assertEqual(len(today | search | yesterday), 14)

    def test_matched_trials(self):
        rows = table("note-choices.csv")
        self.assertEqual([int(r["trial"]) for r in rows], list(range(1, 25)))
        for i, order in enumerate(("HKS", "KSH", "SHK", "HSK", "SKH", "KHS")):
            group = rows[3 * i : 3 * i + 3]
            self.assertEqual("".join(r["note"] for r in group), order)
            self.assertEqual({int(r["seed"]) for r in group}, {1772301 + i})
        self.assertEqual([r["repeat_of"] for r in rows], [""] * 18 + ["3", "2", "1", "17", "16", "18"])
        for r in rows:
            if r["repeat_of"]:
                original = rows[int(r["repeat_of"]) - 1]
                for key in ("seed", "note", "action_group", "reply_group", "minutes", "watch"):
                    self.assertEqual(r[key], original[key])
            self.assertIn(int(r["minutes"]), range(1, 1441))
            self.assertEqual((r["finish"], r["discarded"]), ("stop", "0"))
            self.assertEqual(r["watch"], "1" if r["accepted_action"] == "read" else "")
            if r["accepted_action"] == "write":
                self.assertEqual(r["written_title"], r["note"])
            for verb in ("read", "search"):
                self.assertEqual(r["proposal"] == "matching_" + verb,
                                 r["accepted_action"] == verb and r["target"] == r["note"])
            self.assertEqual(bool(r["action_group"]), bool(r["accepted_action"]))
            self.assertEqual(r["same_body"] == "1", r["proposal"] == "copy")
            self.assertEqual(bool(r["written_title"]), r["accepted_action"] == "write")
        self.assertEqual(Counter(r["proposal"] for r in rows[:18]), {"matching_read": 10, "copy": 7, "write": 1})
        mixed = []
        for i in range(0, 18, 3):
            group = rows[i : i + 3]
            self.assertEqual(len({r["action_group"] for r in group}), 3)
            if len({r["accepted_action"] for r in group}) > 1:
                mixed.append(i // 3 + 1)
        self.assertEqual(mixed, [2])
        for note, counts in {"H": (3, 3, 0), "K": (3, 2, 1), "S": (4, 2, 0)}.items():
            trials = Counter(r["proposal"] for r in rows[:18] if r["note"] == note)
            self.assertEqual(tuple(trials[k] for k in ("matching_read", "copy", "write")), counts)
