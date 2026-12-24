"""Check the published fork observations. No model or network required."""
import csv
import hashlib
import json
import unittest
from collections import Counter
from datetime import datetime, timedelta
from itertools import product
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"


def stamp(s):
    return datetime.strptime(s, "%Y-%m-%dT%H:%M:%SZ")


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


class ForkTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.run_data = json.loads((DOCS / "forks.json").read_bytes())
        with (DOCS / "fork-choices.csv").open(encoding="utf-8", newline="") as f:
            cls.rows = list(csv.DictReader(f))

    def test_room_25_adds_only_the_six_published_offline_steps(self):
        turns = self.run_data["sides"]["offline"]["turns"][:6]
        lines = (DOCS / "room-20-25.jsonl").read_text(encoding="utf-8").splitlines()
        self.assertEqual([json.loads(line)["step"] for line in lines], list(range(20, 26)))
        self.assertEqual([digest(line) for line in lines], [t["entry_sha256"] for t in turns])

    def test_proposed_actions_stay_separate_from_repeats_and_failures(self):
        with (DOCS / "guide-check.csv").open(encoding="utf-8", newline="") as f:
            trials = list(csv.DictReader(f))
        by_id = {r["trial"]: r for r in trials}
        self.assertEqual(len(trials), len(by_id))
        for row in trials:
            self.assertEqual(bool(row["action_id"]), row["action"] != "invalid")
            if row["finish"] == "length":
                self.assertFalse(row["action_id"])
            if row["repeat_of"]:
                original = by_id[row["repeat_of"]]
                for key in ("step", "format", "guide", "seed"):
                    self.assertEqual(row[key], original[key])
        main = [r for r in trials if not r["repeat_of"]]
        steps = [r for r in main if r["trial"].startswith("s")]
        fields = [r for r in main if r["trial"].startswith("f")]
        self.assertEqual((len(trials), len(steps), len(fields)), (60, 32, 16))
        self.assertFalse(any(r["action"] == "recall 2" for r in steps))
        writes = [r for r in steps if r["action"] == "write"]
        self.assertEqual((len(writes), sum(bool(r["same_text_as"]) for r in writes)), (19, 11))
        passes = Counter((r["format"], r["guide"]) for r in fields if r["action_id"])
        self.assertEqual(passes, {("schema", "example"): 2, ("schema", "fields"): 3})
        self.assertEqual(sum(r["finish"] == "length" for r in fields), 6)
        self.assertEqual([(r["finish"], r["three_dots_in"]) for r in fields if r["three_dots_in"]],
                         [("length", "aim next method")])

    def test_returns_after_service_failures(self):
        with (DOCS / "returns.csv").open(encoding="utf-8", newline="") as f:
            rows = list(csv.DictReader(f))
        self.assertEqual([r["journal"] for r in rows], ["first-seven"] * 4 + ["room-25"] * 2)
        self.assertEqual([int(r["step"]) for r in rows], [8, 9, 10, 11, 26, 27])
        for run in (rows[:4], rows[4:]):
            self.assertEqual((run[0]["cause"], run[0]["late_seconds"]), ("fork", ""))
            for previous, current in zip(run, run[1:]):
                self.assertEqual(stamp(current["utc"]) - stamp(previous["alarm_utc"]),
                                 timedelta(seconds=int(current["late_seconds"])))
        for r in (rows[1], rows[2], rows[4]):
            self.assertEqual((r["error"], r["action"], r["minutes"]), ("HTTP 503", "", ""))
            self.assertEqual(stamp(r["alarm_utc"]) - stamp(r["utc"]), timedelta(hours=1))
        breath = json.loads((DOCS / "lookup-history.json").read_bytes())["run"]["turns"]
        self.assertEqual(rows[3]["aim"], rows[0]["text"])
        self.assertEqual(rows[3]["next"], breath[5]["plan"]["aim"])
        room = json.loads((DOCS / "missed-phrase.json").read_bytes())["room"]
        self.assertEqual((rows[-1]["same_text_as"], rows[-1]["title"]),
                         ("4", room[3]["plan"]["action"]["title"]))

    def test_both_forks_start_at_twenty(self):
        run = self.run_data
        room = json.loads((DOCS / "missed-phrase.json").read_bytes())["room"]
        lines = "".join(json.dumps(t, ensure_ascii=False, separators=(",", ":")) + "\n" for t in room)
        self.assertEqual((len(room), digest(lines)), (19, run["parent"]["sha256"]))
        self.assertEqual(len({p["id"] for p in run["feed"]["items"]}), 6)
        for name, side in run["sides"].items():
            self.assertEqual(side["web"], name == "online")
            turns = side["turns"]
            self.assertEqual(turns[0]["utc"], run["start"])
            self.assertEqual(turns[0]["cause"], "fork")
            self.assertEqual(turns[0]["last_find_copies"], 1)
            self.assertFalse(turns[0]["previous_note_in_view"])
            self.assertLessEqual(len(turns), 8)
            self.assertEqual(len(turns) == 8, side["stopped"] == "eight decisions")
            for i, t in enumerate(turns):
                self.assertEqual(t["step"], i + 20)
                self.assertRegex(t["entry_sha256"], r"^[0-9a-f]{64}$")
                at = stamp(t["utc"])
                self.assertLess(at, stamp(run["start"]) + timedelta(hours=8))
                if i and t["cause"] == "due":
                    self.assertGreaterEqual(at, stamp(turns[i - 1]["alarm"]))
                delay = 60 if t["result"] == "failed" else t["requested_minutes"]
                self.assertEqual(stamp(t["alarm"]), at + timedelta(minutes=delay))
                if t.get("saw_step"):
                    self.assertEqual(t["saw_step"], turns[i - 1]["returned_step"])
                if not side["web"]:
                    self.assertNotIn(t["action"], ("read", "search"))
        a = run["sides"]["offline"]["turns"]
        b = run["sides"]["online"]["turns"]
        # The first goals differ by the opening verb. The actions differ too.
        self.assertEqual(a[0]["aim"], "explore how shadows ripple as light angle shifts slowly")
        self.assertEqual(b[0]["aim"], "observe how shadows ripple as light angle shifts slowly")
        self.assertEqual((a[0]["action"], b[0]["action"]), ("recall", "write"))
        self.assertEqual((a[0]["returned_step"], a[1]["saw_step"]), (4, 4))
        self.assertEqual(a[1]["work_in_view"][0]["text_sha256"], digest(room[3]["plan"]["action"]["text"]))
        self.assertEqual(b[1]["work_in_view"][0]["text_sha256"], b[0]["text_sha256"])
        self.assertEqual([a[1]["work_in_view"][0]["via"], b[1]["work_in_view"][0]["via"]], ["recalled", "last"])
        self.assertIn("15-degree", a[0]["next"])
        self.assertIn("5-degree", b[0]["next"])
        for step, angle, delay in [(a[1], 10, 30), (b[1], 5, 60)]:
            self.assertEqual(step["title"], f"shadows at {angle}-degree increments")
            self.assertEqual(step["requested_minutes"], delay)
        self.assertEqual(b[0]["title"], room[3]["plan"]["action"]["title"])
        self.assertEqual((b[0]["result"], b[0]["characters"], b[0]["revises"]), ("written", 560, None))
        self.assertEqual((a[0]["requested_minutes"], b[0]["requested_minutes"]), (30, 30))

        self.assertEqual(a[2]["title"], "shadows at 15-degree increments")
        self.assertEqual(a[2]["utc"], a[1]["alarm"])
        self.assertLess(a[2]["utc"], b[1]["alarm"])
        self.assertEqual(a[2]["alarm"], b[1]["alarm"])
        self.assertEqual(a[3]["utc"], b[2]["utc"])
        self.assertEqual(a[3]["utc"], a[2]["alarm"])
        self.assertEqual(a[3]["title"], "shadows at 20-degree increments")
        self.assertEqual((b[2]["action"], b[2]["result"]), ("find", "not_recalled"))
        self.assertEqual(b[2]["phrase"], "shadow ripples like ink in water")
        self.assertEqual(b[0]["title"], "shadows ripple like ink in water")
        self.assertTrue({4, 20}.issubset(b[2]["titles_in_view"]))
        self.assertEqual(a[3]["alarm"], b[2]["alarm"])
        self.assertEqual(a[4]["utc"], b[3]["utc"])
        self.assertEqual(a[4]["utc"], b[2]["alarm"])
        self.assertEqual(a[4]["title"], "shadows at 25-degree increments")
        self.assertEqual((b[3]["action"], b[3]["result"], b[3]["previous_miss_in_view"]), ("search", "found", 22))
        self.assertEqual(b[3]["query"], "shadow movement with changing light angle")
        self.assertEqual(b[3]["page_ids"], [217296, 71656916, 4692632, 21392957])
        self.assertEqual(b[3]["page_titles"], ["Shadow", "Sparkling", "Portrait photography", "Phototaxis"])
        self.assertTrue(set(b[3]["page_ids"]).isdisjoint(p["id"] for p in run["feed"]["items"]))
        self.assertEqual((a[5]["utc"], a[5]["result"]), (a[4]["alarm"], "recalled"))
        self.assertLess(a[5]["utc"], b[3]["alarm"])
        self.assertEqual(a[5]["alarm"], b[3]["alarm"])
        self.assertEqual(a[5]["phrase"], room[3]["plan"]["action"]["title"])
        self.assertIn(4, a[5]["titles_in_view"])
        self.assertEqual(a[5]["returned_step"], 4)

    def test_the_note_preceded_the_search_results(self):
        sides = self.run_data["sides"]
        offline = sides["offline"]["turns"]
        online = sides["online"]["turns"]
        old, search, draft = online[1], online[3], online[4]
        lookup = offline[6]
        self.assertEqual(draft["utc"], lookup["utc"])
        self.assertEqual((lookup["saw_step"], lookup["result"]), (4, "not_recalled"))
        self.assertEqual(lookup["work_in_view"][0]["text_sha256"], offline[1]["work_in_view"][0]["text_sha256"])
        self.assertEqual(draft["search_in_view"], search["step"])
        self.assertEqual((draft["action"], draft["read_choices"]), ("write", 10))
        self.assertEqual((draft["title"], draft["revises"]), (old["title"], None))
        self.assertEqual((len(draft["fiction"]), digest(draft["fiction"])), (625, draft["text_sha256"]))
        self.assertEqual(search["next"], draft["next"])
        for word in ("concrete", "sand", "metal"):
            self.assertIn(word, search["next"])
            self.assertNotIn(word, search["query"])
            self.assertIn(word, draft["fiction"])
        self.assertEqual(self.run_data["word_check"]["observations"], [
            {"step": 23, "input_fields": [], "output_fields": ["next"]},
            {"step": 24, "input_fields": ["purpose"], "output_fields": ["next", "action"]},
        ])

    def test_shared_wake_after_the_search(self):
        sides = self.run_data["sides"]
        offline = sides["offline"]["turns"]
        online = sides["online"]["turns"]
        last, other = offline[7], online[5]
        self.assertEqual(last["utc"], other["utc"])
        self.assertEqual(last["alarm"], other["alarm"])
        self.assertEqual(last["requested_minutes"], 60)
        self.assertEqual((last["action"], last["requested_step"], last["returned_step"]), ("recall", 25, 25))
        self.assertEqual((offline[5]["step"], offline[5]["returned_step"]), (25, 4))
        self.assertIn("15, 20, and 25 degrees", last["next"])
        self.assertEqual(other["work_in_view"][0]["text_sha256"], online[4]["text_sha256"])
        self.assertEqual((other["result"], other["read_choices"], other["characters"]), ("written", 10, 617))
        self.assertIn("sand, concrete, and metal", other["title"])
        self.assertIn("grain structure", other["next"])
        self.assertNotEqual(other["next"], online[4]["next"])

    def test_first_turn_after_one_run_ended(self):
        offline = self.run_data["sides"]["offline"]
        online = self.run_data["sides"]["online"]["turns"]
        self.assertEqual(offline["stopped"], "eight decisions")
        self.assertEqual(offline["turns"][-1]["alarm"], online[6]["utc"])
        for earlier, draft in zip(online[4:6], online[5:7]):
            self.assertEqual(draft["utc"], earlier["alarm"])
            self.assertEqual(draft["work_in_view"][0]["text_sha256"], earlier["text_sha256"])
            self.assertEqual((draft["read_choices"], draft["result"]), (10, "written"))
            self.assertEqual((len(draft["fiction"]), digest(draft["fiction"])),
                             (draft["characters"], draft["text_sha256"]))
        self.assertFalse(any(t["result"] == "read" for t in online[:7]))
        sand = online[6]
        self.assertEqual((sand["title"], sand["characters"]), ("sand shadow diffusion mechanism", 712))
        self.assertIn("the 5-degree angle threshold", sand["fiction"])
        self.assertIn("fine powder", sand["next"])
        self.assertEqual(sand["requested_minutes"], 120)

        check = self.run_data["interval_check"]
        original = json.loads((DOCS / "missed-phrase.json").read_bytes())["room"][4]
        summary = check["entry_5_at_step_20"]
        self.assertEqual((summary["step"], summary["aim"]), (5, original["plan"]["aim"]))
        self.assertIn("5-degree increments", original["plan"]["next"])
        self.assertNotIn("next", summary)
        self.assertIn("5-degree intervals", online[0]["next"])
        inputs = check["steps"]
        self.assertEqual([v["step"] for v in inputs], list(range(20, 27)))
        self.assertEqual(inputs[0]["fields"], {})
        self.assertEqual(inputs[1]["fields"], {"purpose": [1, 0]})
        self.assertEqual(sum(c[1] for v in inputs for c in v["fields"].values()), 0)

    def test_a_second_miss_five_hours_later(self):
        sides = self.run_data["sides"]
        offline, online = (sides[name]["turns"] for name in ("offline", "online"))
        self.assertEqual([len(offline), len(online)], [8, 8])
        self.assertEqual(len({row["utc"] for row in offline + online}), 10)
        for turns, minutes in ((offline, 210), (online, 390)):
            self.assertEqual(stamp(turns[-1]["utc"]) - stamp(turns[0]["utc"]), timedelta(minutes=minutes))
            self.assertEqual(turns[-1]["requested_minutes"], 60)
        first, later = online[2], online[-1]
        self.assertEqual(later["previous_miss_in_view"], first["step"])
        self.assertEqual(stamp(later["utc"]) - stamp(first["utc"]), timedelta(hours=5))
        self.assertEqual(later["work_in_view"][0]["text_sha256"], online[-2]["text_sha256"])
        self.assertIn("fine powder", later["aim"])
        for row in first, later:
            self.assertTrue({4, 20}.issubset(row["titles_in_view"]))
            self.assertEqual(row["phrase"], "shadow ripples like ink in water")
            self.assertEqual((row["action"], row["result"]), ("find", "not_recalled"))
        self.assertEqual(online[0]["title"], "shadows ripple like ink in water")
        self.assertFalse(any(t["result"] == "read" for t in online))

    def test_two_drafts_with_the_same_title(self):
        room = json.loads((DOCS / "missed-phrase.json").read_bytes())["room"]
        for case in self.run_data["lookup_check"]["cases"]:
            online = case["side"] == "online"
            turns = self.run_data["sides"][case["side"]]["turns"]
            works = {t["step"]: (t["plan"]["action"]["title"], t["plan"]["action"]["text"])
                     for t in room if t["outcome"]["kind"] == "written"}
            for turn in turns:
                if turn["step"] > case["through"]:
                    self.assertEqual(turn["phrase"], case["actual_query"])
                    break
                if turn["result"] == "written":
                    text = turn["fiction"]
                    self.assertEqual((len(text), digest(text)), (turn["characters"], turn["text_sha256"]))
                    works[turn["step"]] = (turn["title"], text)
            self.assertEqual(len(works), 5 if online else 7)
            miss, hit, old, later = case["lookups"]
            for probe in (miss, hit):
                query = probe["action"]["text"].lower()
                matches = [n for n, fields in works.items() if any(query in x.lower() for x in fields)]
                self.assertEqual(probe["outcome"].get("step"), max(matches, default=None))
            self.assertEqual(miss["outcome"], {"kind": "not_recalled"})
            self.assertEqual(hit["outcome"]["step"], 20 if online else 4)
            self.assertEqual(old["outcome"]["step"], 4)
            self.assertEqual(later["delivered"], "write" if online else "recall")
            for probe in (hit, old, later):
                if probe["delivered"] == "write":
                    text = works[probe["outcome"]["step"]][1]
                    self.assertEqual((len(text), digest(text)), (probe["characters"], probe["text_sha256"]))

    def test_history_replays(self):
        data = [r for r in self.rows if r["study"] == "history"]
        models = ("Qwen3", "SmolLM3")
        histories = ("empty", "breath-7", "room-7", "room-19")
        feeds = ("off", "timeout", "feed")
        seeds = {r["seed"] for r in data}
        self.assertEqual(len(seeds), 8)
        self.assertCountEqual(((r["model"], r["history"], r["feed"], r["seed"]) for r in data),
                              product(models, histories, feeds, seeds))
        self.assertEqual(Counter(r["model"] for r in data if r["result"] == "rejected"),
                         {"SmolLM3": 25, "Qwen3": 1})
        for r in data:
            if r["feed"] == "off":
                self.assertNotEqual(r["result"], "requested")
            if r["result"] == "rejected":
                self.assertEqual((r["aim_shadow"], r["aim_breath"]), ("0", "0"))
        observed = [(r["feed"], r["action"], r["compared_to_live"]) for r in data if r["compared_to_live"]]
        self.assertCountEqual(observed, [("off", "recall", "same plan"), ("feed", "write", "same kind")])
        examples = {r["history"]: r["query_sha256"] for r in data
                    if r["model"] == "Qwen3" and r["feed"] == "feed" and r["seed"] == "2946059"}
        self.assertEqual(examples["empty"], digest("2026 Huining earthquake cause and aftermath"))
        self.assertEqual(examples["breath-7"], digest("first breath Maya civilization"))
        self.assertEqual(examples["room-19"], digest("shadows and light angle interaction"))

    def test_searches_in_the_follow_up(self):
        rows = [r for r in self.rows if r["study"] == "link"]
        seeds = {r["seed"] for r in rows}
        self.assertEqual(len(seeds), 16)
        self.assertTrue(seeds.isdisjoint(r["seed"] for r in self.rows if r["study"] == "history"))
        histories = ("empty", "breath-7", "room-7")
        feeds = ("six", "omit-maya", "omit-boats")
        expected = list(product(histories, feeds, seeds, ("1",)))
        expected.extend(product(["breath-7"], ["six"], seeds, ["2"]))
        groups = {(r["history"], r["feed"], r["seed"], r["run"]): r for r in rows}
        self.assertCountEqual(groups.keys(), expected)
        self.assertEqual((len(rows), len(self.rows)), (160, 352))
        for r in rows:
            self.assertEqual(r["model"], "Qwen3")
            search = r["action"] == "search" and r["result"] == "requested"
            self.assertEqual(bool(r["query_sha256"]), search)
            if not search:
                self.assertEqual((r["query_maya"], r["query_breath"]), ("0", "0"))

        def joint(r):
            return r["query_breath"] == r["query_maya"] == "1"

        def hits(history, feed, run="1"):
            return {seed for seed in seeds if joint(groups[history, feed, seed, run])}

        counts = [[len(hits(h, f)) for f in feeds] for h in histories]
        self.assertEqual(counts, [[0, 0, 0], [8, 0, 1], [0, 0, 0]])
        with_link = hits("breath-7", "omit-boats")
        without_link = hits("breath-7", "omit-maya")
        self.assertEqual((len(with_link - without_link), len(without_link - with_link)), (1, 0))
        pairs = [(groups["breath-7", "six", s, "1"], groups["breath-7", "six", s, "2"]) for s in seeds]
        same = sum(bool(a["query_sha256"]) and a["query_sha256"] == b["query_sha256"] for a, b in pairs)
        self.assertEqual((same, len(hits("breath-7", "six", "2"))), (8, 5))
        self.assertEqual(len(hits("breath-7", "six") & hits("breath-7", "six", "2")), 5)
        self.assertEqual(sum(bool(a["query_sha256"] and b["query_sha256"]) for a, b in pairs), 15)
        self.assertEqual(Counter(r["result"] for r in rows),
                         {"requested": 117, "miss": 30, "got work": 4, "wrote": 9})
        self.assertFalse(any(r["page"] == "18449273" for r in rows))
