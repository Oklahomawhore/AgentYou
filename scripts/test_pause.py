"""Compare the observed decisions with the fixed-input replays in docs/PAUSE.md."""
import csv
import itertools
import unittest
from pathlib import Path


class Pause(unittest.TestCase):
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
