"""Compare the observed decisions with the fixed-input replays in docs/PAUSE.md."""
import csv
import itertools
import json
import unittest
from datetime import datetime, timedelta
from pathlib import Path


class Pause(unittest.TestCase):
    def test_seven_wakes_and_one_isolated_replay(self):
        docs = Path(__file__).resolve().parents[1] / "docs"
        record = json.loads((docs / "pause.json").read_text(encoding="utf-8"))
        self.assertEqual((record["clock"], record["start"]), ("system", "empty"))
        turns = record["turns"]
        self.assertEqual([t["step"] for t in turns], list(range(1, 8)))
        self.assertEqual([t["cause"] for t in turns], ["birth"] + ["due"] * 6)
        self.assertEqual([t["next_utc"] for t in turns[:-1]], [t["utc"] for t in turns[1:]])
        self.assertEqual(turns[-1]["next_utc"], "2026-12-22T23:55:14Z")
        self.assertEqual(turns[-2]["next"], "search")
        self.assertEqual(len(set(turns[0]["page_ids"])), 4)
        for t in turns:
            start, alarm = (datetime.fromisoformat(t[k].replace("Z", "+00:00")) for k in ("utc", "next_utc"))
            if t["step"] in (2, 3):
                self.assertEqual((t["attention"], t["outcome"]), (None, "failed"))
                self.assertNotIn("scores", t)
                self.assertIn("memory", t["reason"])
            else:
                scores = t["scores"]
                self.assertEqual(t["attention"], max(scores, key=scores.get))
                self.assertAlmostEqual(sum(scores.values()), 1)
            if t["step"] in (1, 4, 5, 6):
                self.assertEqual((t["attention"], t["action"], t["outcome"]), ("change", "search", "found"))
                self.assertEqual(t["alarm_set_by"], "writer")
                self.assertEqual(t["query"], "2018 Sunda Strait tsunami")
                self.assertEqual(t["page_ids"], turns[0]["page_ids"])
                if t["step"] != 1:
                    self.assertEqual(t["same_list_as"], 1)
                minutes = t["minutes"]
            else:
                self.assertIsNone(t["action"])
                self.assertEqual(t["alarm_set_by"], "program")
                minutes = 360 if t["step"] == 7 else 60
            self.assertEqual(alarm - start, timedelta(minutes=minutes))
        self.assertEqual((turns[-1]["attention"], turns[-1]["outcome"]), ("rest", "rested"))

        replay = record["replay"]
        self.assertFalse(replay["writer_called"])
        self.assertEqual(replay["step"], 7)
        with (docs / "pause.csv").open(encoding="utf-8", newline="") as file:
            measured = {(r["series"], int(r["trial"])): r for r in csv.DictReader(file)}
        last = measured["live", 7]
        changed = measured[replay["series"], replay["trial"]]
        for key in ("utc", "latest_step", "method", "feed_age_seconds"):
            self.assertEqual(changed[key], last[key])
        for key in ("requested_minutes", "elapsed_seconds"):
            self.assertEqual(int(changed[key]), replay[key])
        for t, row in [(turns[5], measured["live", 6]), (turns[6], last), (replay, changed)]:
            self.assertEqual(t.get("utc", turns[-1]["utc"]), row["utc"])
            self.assertEqual(t["attention"], row["choice"])
            self.assertEqual(t["scores"], {k: float(row[k]) for k in ("change", "rest", "continue")})

    def test_one_field_at_a_time(self):
        path = Path(__file__).resolve().parents[1] / "docs" / "pause.csv"
        with path.open(encoding="utf-8", newline="") as file:
            rows = list(csv.DictReader(file))
        self.assertEqual(len(rows), 46)
        by_series = {}
        scores = {}
        for r in rows:
            wait = int(r["requested_minutes"])
            self.assertEqual(int(r["elapsed_seconds"]), 60 * wait)
            key = (r["method"], int(r["latest_step"]), r["utc"], wait, int(r["feed_age_seconds"]))
            values = {k: float(r[k]) for k in ("change", "rest", "continue")}
            self.assertTrue(all(0 <= p <= 1 for p in values.values()))
            self.assertAlmostEqual(sum(values.values()), 1)
            self.assertEqual(r["choice"], max(values, key=values.get))
            self.assertEqual(scores.setdefault(key, values), values)
            series = by_series.setdefault(r["series"], [])
            self.assertEqual(int(r["trial"]), len(series) + (6 if r["series"] == "live" else 1))
            series.append(key)

        live = by_series["live"]
        self.assertEqual(live, [
            ("", 5, "2026-12-22T17:25:14Z", 5, 8700),
            ("research", 6, "2026-12-22T17:55:14Z", 30, 10500),
        ])
        self.assertEqual(set(by_series), {"live", "grouped", "split"})
        grouped = by_series["grouped"]
        split = by_series["split"]
        self.assertEqual(grouped[-2:], live)
        self.assertEqual(split[-2:], live)
        methods, histories, *_ = zip(*live)
        self.assertCountEqual(grouped[:-2], [
            (m, h, *t[2:]) for m, h, t in itertools.product(methods, histories, live)
        ])
        self.assertCountEqual(split[:-2], itertools.product(*zip(*live)))

        def choice(key):
            return max(scores[key], key=scores[key].get)

        sixth, seventh = live
        self.assertEqual([choice(k) for k in live], ["change", "rest"])
        self.assertEqual(choice((*seventh[:3], sixth[3], seventh[4])), "change")
        for i, count in enumerate([7, 1, 1, 9, 1]):
            pairs = [(k, (*k[:i], seventh[i], *k[i + 1:])) for k in scores if k[i] == sixth[i]]
            self.assertEqual(len(pairs), 16)
            self.assertEqual(sum(choice(a) != choice(b) for a, b in pairs), count)
