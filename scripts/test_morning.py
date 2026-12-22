"""Check the two real decisions at midnight UTC and their following alarms."""
import csv
import json
import unittest
from datetime import datetime, timedelta
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"


class MorningTest(unittest.TestCase):
    def test_two_shared_wakes(self):
        data = json.loads((DOCS / "morning.json").read_bytes())
        self.assertEqual(data["common_steps"], 26)
        self.assertEqual(len(set(data["new_day"]) & set(data["day_before"])), 2)
        self.assertEqual(data["common_read"]["chars"], 960)
        parent, fork = (data["runs"][n] for n in ("parent", "fork"))
        self.assertEqual(parent["day_feed_sha256"], fork["day_feed_sha256"])
        self.assertNotEqual(parent["day_input_sha256"], fork["day_input_sha256"])
        for run, size, step, delay in [(parent, 6, 30, 3600), (fork, 14, 29, 5623)]:
            self.assertEqual(run["titles_offered"], size)
            last, wake = run["turns"][-2:]
            self.assertEqual((last["scheduled"], wake["cause"]), (wake["at"], "day"))
            self.assertEqual((wake["step"], wake["at"]), (step, "2026-12-22T00:00:00Z"))
            gap = datetime.fromisoformat(wake["at"][:-1]) - datetime.fromisoformat(last["at"][:-1])
            self.assertEqual(gap.total_seconds(), delay)
            self.assertEqual((last["minutes"], wake["minutes"]), (120, 60))
            self.assertEqual(run["note_received"], last["next_note"])
            self.assertNotEqual(last["action"], wake["action"])
            self.assertTrue(all(t["aim_matches_common"] for t in run["turns"]))
            self.assertEqual((wake["result"], len(wake["result_ids"])), ("found", 4))
        left, right = parent["turns"], fork["turns"]
        for a, b in zip(left[:2], right[:2]):
            self.assertEqual(a["action"], b["action"])
            self.assertEqual(a["result_hashes"], b["result_hashes"])
        self.assertEqual(left[-1]["result_hashes"], left[1]["result_hashes"])
        self.assertIsNone(right[-1]["previous_exact_action"])
        self.assertEqual(right[-1]["result_ids"][2], 14227171)

        for run in (parent, fork):
            hour = run["one_hour_later"]
            self.assertEqual(hour["at"], run["turns"][-1]["scheduled"])
            self.assertEqual(hour["at"], "2026-12-22T01:00:00Z")
            self.assertEqual((hour["cause"], hour["minutes"]), ("due", 120))
            self.assertEqual(hour["scheduled"], "2026-12-22T03:00:00Z")
            self.assertEqual(hour["searchable_steps"], [26])
            self.assertEqual(hour["result"], "not_recalled")
        original, copy = (r["one_hour_later"] for r in (parent, fork))
        self.assertEqual(original["aim"], data["aim"].replace(
            "major European hubs", "Germany, France, and Belgium"))
        self.assertEqual(copy["aim"], data["aim"])
        self.assertEqual(len(original["action"]["text"]), 94)
        for step in (27, 29):
            self.assertEqual(original["action"], left[step - 27]["action"])
        self.assertEqual(original["earlier_identical_lookups"], [27, 29])
        self.assertEqual(copy["earlier_identical_lookups"], [])
        self.assertEqual(right[-1]["next_note"], "find: '" + right[-1]["action"]["query"] + "'")
        self.assertEqual(copy["action"]["kind"], "find")
        self.assertEqual(copy["action"]["text"], right[-1]["action"]["query"].replace(
            "between Serbia and Germany", "from Serbia to Germany"))

    def test_shared_pages_depend_on_when_each_copy_saw_the_feed(self):
        data = json.loads((DOCS / "morning.json").read_bytes())
        replay = data["feed_replay"]
        today = replay["page_ids"]
        self.assertEqual(len(today), len(data["new_day"]))
        for name, step, count in [("parent", 8, 2), ("fork", 27, 3)]:
            before = replay[name]
            common = [page for page in today if page in before["page_ids"]]
            self.assertEqual(before["previous"]["step"], step)
            self.assertEqual(before["previous"]["also_listed_page_ids"], common)
            self.assertEqual(len(common), count)
        differ = set(replay["fork"]["page_ids"]) - set(replay["parent"]["page_ids"])
        self.assertEqual(differ, {today[data["new_day"].index("2026 Kulti coal mine disaster")]})

    def test_search_links_after_a_lookup(self):
        with (DOCS / "morning.csv").open(encoding="utf-8", newline="") as file:
            rows = list(csv.DictReader(file))
        with (DOCS / "first-day.csv").open(encoding="utf-8", newline="") as file:
            day = next(r for r in csv.DictReader(file) if r["run"] == "web" and r["step"] == "24")
        self.assertEqual(len(rows), 21)
        for name, end in [("parent", 40), ("fork", 33)]:
            run = [r for r in rows if r["run"] == name]
            self.assertEqual([int(r["step"]) for r in run], list(range(27, end + 1)))
            for previous, current in zip(run, run[1:]):
                self.assertEqual(previous["next_utc"], current["utc"])
            last = {day["page_hashes"]: 24}
            links = []
            for step, row in enumerate(run, 27):
                self.assertEqual(row["replay_links"], " ".join(links))
                recent = links[0] if links and links[0].startswith(f"{step - 1}=") else ""
                self.assertEqual(row["replay_06833fc"], recent)
                hashes = row["page_hashes"]
                if row["action"] == "find":
                    self.assertEqual((row["result"], hashes), ("not_recalled", ""))
                else:
                    self.assertEqual((row["action"], row["result"]), ("search", "found"))
                    self.assertEqual(len(hashes.split()), 4)
                    if hashes in last:
                        links.insert(0, f"{step}={last[hashes]}")
                    last[hashes] = step
            if name == "parent":
                start, last_miss = (datetime.fromisoformat(run[i]["utc"][:-1]) for i in (0, 10))
                self.assertEqual(last_miss - start, timedelta(hours=12, minutes=30))
                self.assertEqual([r["action"] for r in run[:11]], ["find", "search"] * 5 + ["find"])
                for group in [run[:11:2], run[1:11:2]]:
                    self.assertEqual(len({r["terms"] for r in group}), 1)
                self.assertNotEqual(run[11]["terms"], run[9]["terms"])
                self.assertEqual({r["page_hashes"] for r in run[1:11:2]}, {day["page_hashes"]})
                self.assertEqual(run[11]["replay_links"], "36=34 34=32 32=30 30=28 28=24")
                self.assertEqual(run[11]["replay_06833fc"], "")
            else:
                self.assertEqual(run[5]["utc"], "2026-12-22T04:00:00Z")
                self.assertEqual(run[5]["terms"], run[2]["terms"])
                self.assertEqual((run[5]["action"], run[2]["action"]), ("find", "search"))

    def test_one_new_list_of_four_previously_returned_pages(self):
        fork = json.loads((DOCS / "morning.json").read_bytes())["later_fork"]
        read = json.loads((DOCS / "first-read.json").read_bytes())
        with (DOCS / "first-day.csv").open(encoding="utf-8", newline="") as file:
            results = {
                int(r["step"]): (r["detail"].split(" (")[0].split()[2:], r["page_hashes"].split())
                for r in csv.DictReader(file) if r["run"] == "web" and r["result"] == "found"
            }
        results[25] = (list(map(str, fork["step_25_page_ids"])), [])
        with (DOCS / "morning.csv").open(encoding="utf-8", newline="") as file:
            for r in csv.DictReader(file):
                if r["run"] == "parent" and r["result"] == "found":
                    results[int(r["step"])] = (r["pages"].split(), r["page_hashes"].split())

        self.assertEqual((fork["parent_steps"], fork["step"], fork["cause"]), (40, 41, "fork"))
        pages = fork["ordered_pages"]
        ids = [str(p["page"]) for p in pages]
        self.assertEqual(len(set(ids)), 4)
        self.assertFalse(any(set(past) == set(ids) for past, _ in results.values()))
        history = {}
        unchanged = []
        for page, item in zip(ids, pages):
            step = max(n for n, (past, _) in results.items() if page in past)
            prior, hashes = results[step]
            if item["sha256"] == hashes[prior.index(page)]:
                unchanged.append(page)
            history[page] = {"search_step": step}
            if item["page"] == read["page"]:
                history[page]["read_step"] = read["read"]["step"]
        self.assertEqual(unchanged, [ids[0]])
        self.assertEqual([v["search_step"] for v in history.values()], [8, 36, 40, 40])
        self.assertEqual(history[ids[2]]["read_step"], 26)
        self.assertEqual(fork["replay"]["page_history"], history)
