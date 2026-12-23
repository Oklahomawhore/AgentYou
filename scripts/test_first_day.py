"""Recount the recorded time windows and repeated choices without a model."""
import csv
import json
import unittest
from datetime import datetime, timedelta
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"


def utc(value):
    return datetime.strptime(value, "%Y-%m-%dT%H:%M:%SZ")


class FirstDayTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.runs = {k: [] for k in ("web", "room", "fork", "reader")}
        with (DOCS / "first-day.csv").open(encoding="utf-8", newline="") as f:
            for row in csv.DictReader(f):
                cls.runs[row["run"]].append(row)

        with (DOCS / "methods.csv").open(encoding="utf-8", newline="") as f:
            cls.methods = list(csv.DictReader(f))
        cls.history = {(r["run"], int(r["step"])): r for r in cls.methods}

    def test_clocks(self):
        for name, rows in self.runs.items():
            start = 20 if name == "fork" else 1
            end = utc(rows[0]["utc"]) + timedelta(hours=24 if name in ("room", "web") else 8)
            self.assertEqual(rows[0]["cause"], "fork" if start == 20 else "birth")
            for i, row in enumerate(rows):
                step = i + start
                self.assertEqual(int(row["step"]), step)
                at = utc(row["utc"])
                self.assertLess(at, end)
                if i:
                    previous = utc(rows[i-1]["scheduled_utc"])
                    self.assertEqual(at < previous, row["cause"] == "revision")
                minutes = 60 if row["result"] == "failed" else int(row["requested_minutes"])
                midnight = at.replace(hour=0, minute=0, second=0) + timedelta(days=1)
                self.assertEqual(utc(row["scheduled_utc"]), min(at + timedelta(minutes=minutes), midnight))
                for key in ("first_aim", "first_next", "first_method", "first_action"):
                    value = row[key]
                    if value not in ("", "clear"):
                        self.assertTrue(start <= int(value) <= step)
                        self.assertEqual(rows[int(value) - start][key], value)
            if name == "reader":
                self.assertLessEqual(len(rows), 8)
            if name != "reader" or len(rows) < 8:
                self.assertGreaterEqual(utc(rows[-1]["scheduled_utc"]), end)

    def test_one_action_many_descriptions(self):
        room = self.runs["room"]
        source = json.loads((DOCS / "missed-phrase.json").read_bytes())["room"]
        first = {}
        for i, t in enumerate(source, 1):
            row = room[i-1]
            self.assertEqual((row["utc"], row["result"]), (t["time"], t["outcome"]["kind"]))
            for k, value in t["plan"].items():
                if k in ("aim", "next", "method", "action") and value:
                    key = (k, json.dumps(value, sort_keys=True))
                    self.assertEqual(row["first_" + k], str(first.setdefault(key, i)))
        phrase = source[2]["plan"]["action"]["text"]
        self.assertEqual(phrase, source[4]["plan"]["action"]["text"])
        self.assertNotIn(phrase, source[1]["plan"]["action"]["text"].lower())
        self.assertEqual(phrase, source[3]["plan"]["action"]["title"])
        self.assertEqual((room[2]["result"], room[4]["detail"]), ("not_recalled", "step 4"))
        misses = room[5:]
        self.assertEqual(len(misses), 23)
        self.assertEqual({r["result"] for r in misses}, {"not_recalled"})
        self.assertEqual({r["argument"] for r in misses}, {"shadows ripple at 10 degrees"})
        self.assertEqual({r["first_action"] for r in misses}, {"6"})
        self.assertEqual(len({r["first_method"] for r in misses}), 15)
        self.assertEqual(len({r["first_aim"] for r in misses}), 7)
        self.assertEqual(len({r["first_next"] for r in misses}), 9)

    def test_method_rows_match_the_seven_public_histories(self):
        # The railway fork and the first offline fork both use "fork" in
        # their original files. Keep their step numbers in separate journals.
        self.assertEqual(len(self.methods), len(self.history))
        observations = {}

        def record(run, row):
            key = run, int(row["step"])
            self.assertNotIn(key, observations)
            action = row["action"]
            observations[key] = (row["utc"], "" if action.startswith("rejected ") else action, row["result"])

        for run, rows in self.runs.items():
            for row in rows:
                record(run, row)
        last = json.loads((DOCS / "first-read.json").read_bytes())["opportunities"][-1]
        observations["web", last["result_step"]] = (last["result_utc"], "search", "found")
        observations["web", last["choice_step"]] = (last["choice_utc"], last["action"], last["result"])
        with (DOCS / "morning.csv").open(encoding="utf-8", newline="") as f:
            for row in csv.DictReader(f):
                record({"parent": "web", "fork": "rail"}[row["run"]], row)
        sides = json.loads((DOCS / "forks.json").read_bytes())["sides"]
        for name, run in [("online", "light"), ("offline", "dark")]:
            for row in sides[name]["turns"]:
                record(run, row)

        for (run, step), row in self.history.items():
            self.assertEqual(observations.pop((run, step)), (row["utc"], row["action"], row["result"]))
            for field in ("method_id", "action_id", "pair_id"):
                if not row[field]:
                    continue
                first = int(row[field])
                self.assertTrue(1 <= first <= step)
                source = run
                if run == "rail" and first <= 26:
                    source = "web"
                elif run in ("fork", "dark", "light") and first <= 19:
                    source = "room"
                earlier = self.history[source, first]
                self.assertEqual(earlier[field], row[field])
                if field == "pair_id":
                    self.assertEqual((earlier["action_id"], earlier["result"]), (row["action_id"], row["result"]))
        self.assertFalse(observations)

    def test_method_at_the_next_wake(self):
        changes, same, absent = [], [], []
        visible = 0
        for (run, step), row in self.history.items():
            after = self.history.get((run, step + 1))
            if row["method_id"] and after:
                self.assertIn(row["method_at_next"], ("present", "absent"))
                if row["method_at_next"] == "absent":
                    absent.append((run, step, after["result"]))
                else:
                    visible += 1
            else:
                self.assertEqual(row["method_at_next"], "")
            before = self.history.get((run, step - 1))
            if before and before["method_id"] and row["method_id"]:
                group = same if before["method_id"] == row["method_id"] else changes
                group.append((before, row, after))

        self.assertEqual((len(self.history), visible), (111, 83))
        self.assertEqual(absent, [("fork", 22, "written"), ("fork", 25, "written"), ("fork", 31, "not_recalled")])
        self.assertEqual((len(changes), len(same)), (65, 19))
        self.assertEqual(sum(a["action_id"] == b["action_id"] for a, b, _ in changes), 16)
        self.assertEqual(sum(a["action_id"] != b["action_id"] for a, b, _ in same), 7)
        self.assertEqual(sum(not c for _, _, c in changes), 6)
        shown = [(b, c) for _, b, c in changes if b["method_at_next"] == "present"]
        completed = [(b, c) for b, c in shown if c["result"] != "failed"]
        self.assertEqual((len(shown), len(completed)), (58, 57))
        immediate = [(b, c) for b, c in completed if b["action_id"] == c["action_id"]]
        self.assertEqual(len(immediate), 18)
        self.assertTrue(all(b["pair_id"] == c["pair_id"] for b, c in immediate))
        self.assertEqual(sum(int(c["pair_id"]) < int(c["step"]) for _, c in completed), 35)

    def test_search_results_and_faults(self):
        web = self.runs["web"]
        self.assertEqual(len(web), 24)
        self.assertEqual({r["action"] for r in web}, {"search", "rejected search"})
        self.assertEqual([int(r["step"]) for r in web
                          if r["result"] == "failed" and r["requested_minutes"] == "120"], [9, 11, 13])
        self.assertEqual(web[1]["first_action"], web[3]["first_action"])
        self.assertEqual(web[1]["detail"] + " (same list as step 2)", web[3]["detail"])
        self.assertEqual([r["argument"] for r in web[5:7]], ["106 characters", "104 characters"])
        self.assertEqual([r["detail"] for r in web[8:21]], ["connection failed"] * 10 + ["HTTP 500"] * 3)
        self.assertEqual([r["result"] for r in web[21:23]], ["found", "found"])
        self.assertEqual(web[14]["requested_minutes"], "30")
        self.assertEqual(utc(web[14]["scheduled_utc"]) - utc(web[14]["utc"]), timedelta(hours=1))
        lists = [r["detail"].split(" (")[0] for r in web if r["result"] == "found"]
        ids = {int(page) for matches in lists for page in matches.removeprefix("page IDs ").split()}
        self.assertEqual((len(lists), len(ids)), (9, 25))
        for r in web:
            hashes = r["page_hashes"].split()
            if r["result"] == "found":
                self.assertEqual(len(hashes), len(r["detail"].split(" (")[0].split()) - 2)
            else:
                self.assertEqual(hashes, [])
            for digest in hashes:
                self.assertRegex(digest, r"^[0-9a-f]{64}$")
        self.assertEqual(web[1]["page_hashes"], web[3]["page_hashes"])
        self.assertEqual(web[21]["first_action"], web[23]["first_action"])
        for field in ("detail", "page_hashes"):
            a, b = (web[i][field].split() for i in (21, 23))
            self.assertNotEqual(a, b)
            self.assertEqual(a, b[:-2] + b[-2:][::-1])

    def test_a_draft_and_a_rejected_read(self):
        row = next(r for r in self.runs["fork"] if r["step"] == "28")
        self.assertEqual((row["action"], row["result"], row["detail"]), ("write", "written", "551 characters"))
        self.assertIn("Controlled Observation", row["argument"])
        follow = next(r for r in self.runs["fork"] if r["step"] == "29")
        self.assertEqual((follow["action"], follow["argument"], follow["result"]),
                         ("find", "shadows ripple at 10.1 degrees", "not_recalled"))
        other = next(r for r in self.runs["fork"] if r["step"] == "30")
        self.assertEqual((other["action"], other["argument"], other["result"]),
                         ("find", "shadows ripple at 9.9 degrees", "not_recalled"))
        self.assertEqual(other["first_next"], follow["first_next"])
        self.assertNotEqual(other["first_action"], follow["first_action"])
        again = next(r for r in self.runs["fork"] if r["step"] == "31")
        self.assertNotEqual(again["first_next"], other["first_next"])
        for key in ("first_action", "first_aim", "first_method", "requested_minutes", "result"):
            self.assertEqual(again[key], other[key])
        first_phrase = next(r for r in self.runs["fork"] if r["step"] == "32")
        self.assertEqual((first_phrase["argument"], first_phrase["result"]),
                         ("shadows ripple at 10 degrees", "not_recalled"))
        title = row["argument"].lower()
        self.assertNotIn(first_phrase["argument"], title)
        self.assertTrue(title.startswith(first_phrase["argument"].replace("shadows", "shadow")))
        final_pair = self.runs["fork"][-2:]
        self.assertEqual([r["step"] for r in final_pair], ["33", "34"])
        self.assertEqual([r["requested_minutes"] for r in final_pair], ["30", "60"])
        self.assertEqual({r["argument"] for r in final_pair}, {"shadows ripple at 10.01 degrees"})
        self.assertEqual({r["result"] for r in final_pair}, {"not_recalled"})
        for key in ("first_aim", "first_method"):
            self.assertNotEqual(final_pair[0][key], final_pair[1][key])
        self.assertEqual(utc(final_pair[-1]["scheduled_utc"]) - utc(self.runs["fork"][0]["utc"]),
                         timedelta(hours=8))
        reader = self.runs["reader"]
        self.assertEqual((reader[0]["action"], reader[0]["argument"]), ("rejected read", "included own text"))
        self.assertEqual(reader[0]["result"], "failed")
        self.assertEqual(len(reader), 5)
        for r in reader[1:4]:
            self.assertEqual((r["action"], r["requested_minutes"]), ("rest", "120"))
            for key in ("first_aim", "first_method", "first_next", "first_action"):
                self.assertEqual(r[key], "2")

        fifth = reader[-1]
        self.assertEqual((fifth["action"], fifth["result"], fifth["requested_minutes"]), ("search", "found", "120"))
        self.assertEqual(fifth["detail"], "page IDs 328159 6866893 187752 15580374")

    def test_aim_matches_an_incoming_note(self):
        matches, compared = set(), 0
        for name, rows in self.runs.items():
            for row in rows:
                value = row["aim_matches_note"]
                if not row["purpose_step"] or not row["first_aim"]:
                    self.assertEqual(value, "")
                    continue
                self.assertIn(value, ("yes", "no"))
                compared += 1
                if value == "yes":
                    matches.add((name, row["step"], row["result"]))
        self.assertEqual(compared, 62)
        self.assertEqual(matches, {
            ("room", "2", "written"), ("room", "9", "not_recalled"), ("reader", "5", "found"),
        })

    def test_titles_offered_when_deciding(self):
        web = self.runs["web"]
        prompts, pages = [], []
        for i, row in enumerate(web):
            recent = [r["step"] for r in web[max(0, i - 16):i] if r["result"] == "found"]
            self.assertEqual(row["replay_from"].split(), recent[-2:])
            offered = row["offered_from"]
            self.assertEqual(offered, str(i) if i and web[i - 1]["result"] == "found" else "")
            if offered:
                prompts.append(i + 1)
                source = web[int(offered) - 1]
                pages.extend(source["detail"].split(" (")[0].removeprefix("page IDs ").split())
        self.assertEqual(prompts, [2, 3, 4, 5, 6, 9, 23, 24])
        self.assertEqual((len(pages), len(set(pages))), (31, 25))
        self.assertEqual((web[9]["offered_from"], web[9]["replay_from"]), ("", "5 8"))

    def test_which_note_was_in_view(self):
        room, fork, web = (self.runs[k] for k in ("room", "fork", "web"))
        self.assertEqual((room[19]["purpose_step"], room[19]["last_find_copies"]), ("19", "15"))
        self.assertEqual((fork[0]["purpose_step"], fork[0]["last_find_copies"]), ("", "1"))
        self.assertEqual((room[19]["result"], fork[0]["detail"]), ("not_recalled", "step 4"))
        self.assertEqual([r["purpose_step"] for r in web[8:22]], ["8"] * 14)
        self.assertEqual(web[22]["purpose_step"], "22")
        self.assertEqual(len({r["first_next"] for r in web[8:21]}), 13)
        self.assertEqual(len({r["first_action"] for r in web[8:21]}), 9)
        for rows in self.runs.values():
            for r in rows:
                if r["purpose_step"]:
                    self.assertLess(int(r["purpose_step"]), int(r["step"]))
                if r["last_find_copies"]:
                    self.assertIn(int(r["last_find_copies"]), range(1, 18))

    def test_method_proposed_and_method_shown(self):
        # A failed action can leave a plan in the journal. The next wake
        # still sees the last method from a completed action.
        web = self.runs["web"]
        self.assertEqual([r["first_method"] for r in web[8:21]], [str(i) for i in range(9, 22)])
        self.assertEqual([r["method_step"] for r in web[8:22]], ["8"] * 14)
        self.assertEqual([r["method_step"] for r in web[22:24]], ["22", "23"])
        self.assertEqual([r["first_method"] for r in web[21:24]], ["22"] * 3)
        room = self.runs["room"]
        self.assertEqual([r["method_step"] for r in room[6:]], [str(i) for i in range(6, 28)])
        fork = self.runs["fork"]
        self.assertEqual([r["step"] for r in fork[:14] if not r["method_step"]], ["20", "23", "26", "32"])
        for rows in self.runs.values():
            by_step = {r["step"]: r for r in rows}
            for row in rows:
                if step := row["method_step"]:
                    self.assertLess(int(step), int(row["step"]))
                    self.assertNotIn(by_step[step]["first_method"], ("", "clear"))
                    self.assertNotEqual(by_step[step]["result"], "failed")

    def test_first_read_after_the_cutoff(self):
        web = self.runs["web"]
        log = json.loads((DOCS / "first-read.json").read_bytes())
        start = utc(web[0]["utc"])
        self.assertEqual(utc(log["start"]), start)
        self.assertEqual(utc(log["first_day_ends"]), start + timedelta(days=1))
        self.assertEqual(log["title"], "High-speed rail in Europe")
        card = log["card_sha256"]
        self.assertEqual([int(r["step"]) for r in web if r["page_hashes"].startswith(card)], [8, 23])
        offers = log["opportunities"]
        self.assertEqual([r["choice_step"] for r in offers], [9, 24, 26])
        self.assertEqual([r["position"] for r in offers], [5, 6, 4])
        self.assertEqual([r["action"] for r in offers], ["search", "search", "read"])
        for r in offers:
            self.assertEqual((r["card_rank"], r["read_options"]), (1, 10))
            self.assertEqual(r["choice_step"], r["result_step"] + 1)
            if r["choice_step"] <= len(web):
                self.assertEqual(web[r["choice_step"] - 1]["result"], r["result"])
        self.assertEqual(offers[-1]["result_utc"], web[-1]["scheduled_utc"])
        self.assertGreater(utc(offers[-1]["result_utc"]), utc(log["first_day_ends"]))
        elapsed = utc(offers[-1]["choice_utc"]) - start
        record = log["read"]
        self.assertEqual(elapsed, timedelta(hours=26, minutes=24, seconds=23))
        self.assertEqual(elapsed.total_seconds(), record["elapsed_seconds"])
        self.assertEqual((record["step"], record["characters"]), (26, 960))
        self.assertEqual(record["source"], "https://en.wikipedia.org/w/index.php?oldid=1389760588")
        self.assertRegex(record["excerpt_sha256"], r"^[0-9a-f]{64}$")

        self.assertEqual(log["checked_request_steps"], [2, 27])
        later = log["following_wake"]
        self.assertEqual((later["step"], later["cause"], later["utc"]), (27, "due", record["next_alarm"]))
        self.assertEqual(later["received_from"], record["step"])
        self.assertEqual(later["received_chars"], record["characters"])
        self.assertEqual(later["received_sha256"], record["excerpt_sha256"])
        self.assertEqual((later["action"], later["result"]), ("find", "not_recalled"))
        self.assertEqual(later["search_step"], offers[-1]["result_step"])
        self.assertEqual(later["local_phrase"], later["previous_query"].replace("transport ", "transport links "))
        self.assertEqual((len(later["local_phrase"]), later["requested_minutes"]), (94, 120))
