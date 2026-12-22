"""A fixed loopback reply tests accelerated time and durable state, offline."""
import json
import subprocess
import sys
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]


class ClockTest(unittest.TestCase):
    def run_with_model(self, command):
        scenes = []

        class Model(BaseHTTPRequestHandler):
            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                scenes.append(json.loads(body["messages"][1]["content"]))
                plan = {
                    "aim": "check the clock",
                    "next": f"decision {len(scenes) + 1}",
                    "minutes": 61,
                    "action": {"kind": "rest"},
                }
                reply = json.dumps({"choices": [{"message": {"content": json.dumps(plan)}}]})
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.end_headers()
                self.wfile.write(reply.encode())

            def log_message(self, *args):
                pass

        with HTTPServer(("127.0.0.1", 0), Model) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            try:
                result = subprocess.run(
                    ["cargo", "run", "--quiet", "--locked", *command(str(server.server_port))],
                    cwd=ROOT, text=True, stdout=subprocess.PIPE, check=True, timeout=180,
                )
            finally:
                server.shutdown()
                thread.join()

        return [json.loads(line) for line in result.stdout.splitlines()], scenes

    def test_eight_restarts(self):
        rows, scenes = self.run_with_model(
            lambda port: ["--example", "wakes", "--", "clock-fixture", port, "1797119700"]
        )
        self.assertEqual((len(rows), len(scenes)), (8, 8))
        self.assertEqual([row["cause"] for row in rows], ["birth", "day"] + ["due"] * 6)
        self.assertEqual(rows[1]["time"], "2026-12-13T00:00:00Z")
        for number, (row, scene) in enumerate(zip(rows, scenes), 1):
            self.assertFalse(scene["web"])
            self.assertEqual(scene["origin"], "")
            self.assertEqual(row["outcome"], {"kind": "rested"})
            self.assertEqual(row["next_at"] - row["at"], 300 if number == 1 else 3660)
            if number > 1:
                self.assertEqual(row["at"], rows[number - 2]["next_at"])
                self.assertEqual(scene["purpose"]["next"], f"decision {number}")
                self.assertEqual(scene["last"]["step"], number - 1)
                self.assertEqual(scene["timing"], {
                    "elapsed_seconds": 300 if number == 2 else 3660,
                    "requested_minutes": 61,
                })

    def test_public_sample_stops_before_the_eighth_decision(self):
        source = json.loads((ROOT / "docs" / "lookup-history.json").read_bytes())
        turns = source["run"]["turns"][:7]
        view = self.check_sample(["first_seven.py"], "first-seven", turns, [2, 1])
        self.assertEqual(view["cause"], "fork")
        recalled = view["recalled"]
        self.assertEqual(recalled["step"], 5)
        self.assertEqual(recalled["observed_at"], turns[4]["time"])
        self.assertEqual(recalled["cause"], "due")
        self.assertEqual(recalled["attention"], "open")
        self.assertEqual(recalled["action"], {"kind": "recall", "step": 3})
        self.assertNotIn("sights", recalled)

    def test_room_fork_starts_after_fourteen_identical_misses(self):
        turns = json.loads((ROOT / "docs" / "missed-phrase.json").read_bytes())["room"]
        self.assertEqual(len(turns), 19)
        view = self.check_sample(["fork_sample.py", "room-19"], "room-19", turns, [4, 2, 1])
        self.assertEqual(view["last"]["action"]["text"], "shadows ripple at 10 degrees")
        self.assertNotIn("purpose", view)
        self.assertNotIn("method", view)
        recent = view["recent_newest_first"]
        self.assertEqual(recent[0], {"step": 19, "result": "not_recalled", "same_phrase_misses": 14})
        self.assertEqual(recent[1:14], [
            {"step": i, "result": "not_recalled"} for i in range(18, 5, -1)
        ])

    def check_sample(self, command, name, expected, works):
        with TemporaryDirectory() as tmp:
            source = Path(tmp) / name
            branch = Path(tmp) / "branch"
            script = [sys.executable, ROOT / "scripts" / command[0], *command[1:]]
            subprocess.run(script, cwd=tmp, check=True, capture_output=True)
            db = source / "life.sqlite"
            before = db.read_bytes()
            self.assertNotEqual(subprocess.run(script, cwd=tmp, capture_output=True).returncode, 0)

            rows, scenes = self.run_with_model(lambda port: [
                "--", "--local", "fixture", "--port", port, "--once",
                "--fork-from", source, "--data-dir", branch,
            ])
            self.assertEqual(len(scenes), 1)
            self.assertEqual((rows[0]["step"], rows[0]["cause"]), (len(expected) + 1, "fork"))
            self.assertEqual(rows[0]["outcome"], {"kind": "rested"})
            self.assertEqual(scenes[0]["last"]["step"], len(expected))
            self.assertEqual([work["step"] for work in scenes[0]["works"]], works)
            self.assertFalse(scenes[0]["web"])
            self.assertEqual(db.read_bytes(), before)
            journal = subprocess.check_output([
                "cargo", "run", "--quiet", "--locked", "--", "--journal", "--data-dir", branch,
            ], cwd=ROOT, timeout=180)
            self.assertEqual([json.loads(line) for line in journal.splitlines()], expected + rows)
            return scenes[0]
