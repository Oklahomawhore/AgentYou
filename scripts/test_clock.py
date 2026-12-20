"""A fixed loopback reply tests accelerated time and durable state, offline."""
import json
import subprocess
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class ClockTest(unittest.TestCase):
    def test_eight_restarts(self):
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
                    ["cargo", "run", "--quiet", "--locked", "--example", "wakes",
                     "--", "clock-fixture", str(server.server_port), "1797119700"],
                    cwd=ROOT, text=True, stdout=subprocess.PIPE, check=True, timeout=180,
                )
            finally:
                server.shutdown()
                thread.join()

        rows = [json.loads(line) for line in result.stdout.splitlines()]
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
