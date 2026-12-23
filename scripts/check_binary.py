"""Check a built CLI in a fresh directory with a local, fixed reply and no model."""
import json
import subprocess
import sys
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from tempfile import TemporaryDirectory

from fork_sample import SAMPLES, build


class Writer(BaseHTTPRequestHandler):
    def do_POST(self):
        if self.path != "/v1/chat/completions" or "Authorization" in self.headers:
            self.send_error(400)
            return
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        self.server.calls.append(json.loads(body["messages"][1]["content"]))
        plan = {"aim": "look back", "next": "compare", "minutes": 30,
                "action": self.server.lookup}
        reply = json.dumps({"choices": [{"finish_reason": "stop",
                                        "message": {"content": json.dumps(plan)}}]}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(reply)))
        self.end_headers()
        self.wfile.write(reply)


def check(exe, root):
    def run(*args):
        return subprocess.check_output([exe, *args], cwd=root, timeout=30, encoding="utf-8")

    print(run("--version").strip())
    for sample, (_, count, _) in SAMPLES.items():
        build(root / sample, sample)
        assert len(run("--journal", "--data-dir", sample).splitlines()) == count

    source = root / "room-19" / "life.sqlite"
    original = source.read_bytes()
    before = run("--journal", "--data-dir", "room-19")
    miss, draft, hit = map(json.loads, before.splitlines()[2:5])
    lookup = miss["plan"]["action"]
    assert lookup == hit["plan"]["action"] == {"kind": "find", "text": draft["plan"]["action"]["title"]}
    assert miss["outcome"] == {"kind": "not_recalled"}
    assert hit["outcome"] == {"kind": "recalled", "step": 4}
    work = draft["plan"]["action"]["text"]
    assert run("--work", "4", "--data-dir", "room-19") == work + "\n"

    child = "fork 二十"
    with HTTPServer(("127.0.0.1", 0), Writer) as server:
        server.lookup = lookup
        server.calls = []
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            line = run("--local", "fixture", "--port", str(server.server_port), "--schema",
                       "--fork-from", "room-19", "--data-dir", child, "--once")
        finally:
            server.shutdown()
            worker.join()
        scene, = server.calls

    assert scene["step"] == 20 and scene["cause"] == "fork" and not scene["web"]
    turn = json.loads(line)
    assert turn["plan"]["action"] == lookup and turn["outcome"] == hit["outcome"]
    assert run("--journal", "--data-dir", child) == before + line
    assert source.read_bytes() == original
    print("Both samples opened. Fork recalled step 4. Original journal unchanged.")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("Use python scripts/check_binary.py PATH_TO_AGENTYOU without -O")
    with TemporaryDirectory() as directory:
        check(Path(sys.argv[1]).resolve(strict=True), Path(directory))
