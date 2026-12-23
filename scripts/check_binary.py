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
                "action": self.server.action}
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

    child, early = "fork 二十", "fork 四"
    with HTTPServer(("127.0.0.1", 0), Writer) as server:
        server.action = lookup
        server.calls = []
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            def fork(sample, target, *options):
                return run("--local", "fixture", "--port", str(server.server_port), "--schema",
                           "--fork-from", sample, "--data-dir", target, "--once", *options)

            line = fork("room-19", child)
            alternative = fork("room-19", early, "--fork-at", "3")
            server.action = draft["plan"]["action"]
            copy = json.loads(fork("room-25", "two drafts"))
            same = subprocess.run(
                [exe, "--local", "fixture", "--port", str(server.server_port), "--once",
                 "--fork-from", "room-19", "--fork-at", "3", "--data-dir", "room-19/."],
                cwd=root, capture_output=True, timeout=10,
            )
            assert same.returncode and b"--data-dir" in same.stderr
        finally:
            server.shutdown()
            worker.join()
        scene, earlier, both = server.calls

    assert scene["step"] == 20 and scene["cause"] == "fork" and not scene["web"]
    turn = json.loads(line)
    assert turn["plan"]["action"] == lookup and turn["outcome"] == hit["outcome"]
    assert run("--journal", "--data-dir", child) == before + line
    # Same lookup, before the original fourth step made the title searchable.
    assert earlier["step"] == 4 and earlier["cause"] == "fork" and earlier["last"]["step"] == 3
    assert [w["step"] for w in earlier["works"]] == [2, 1]
    assert work not in json.dumps(earlier, ensure_ascii=False)
    assert json.loads(alternative)["plan"]["action"] == lookup
    assert json.loads(alternative)["outcome"] == miss["outcome"]
    assert run("--journal", "--data-dir", early) == "".join(before.splitlines(True)[:3]) + alternative
    assert not (source.parent / "life.sqlite.lock").exists()
    assert source.read_bytes() == original
    # Returning the older draft verbatim is a new entry, not a revision.
    assert both["step"] == 26 and both["cause"] == "fork" and both["last"]["step"] == 25
    assert both["recalled"]["step"] == 4 and both["recalled"]["action"]["text"] == work
    recent, = both["earlier_works"]
    assert recent["step"] == 24
    assert run("--work", "24", "--data-dir", "room-25") == recent["action"]["text"] + "\n"
    assert copy["outcome"] == {"kind": "written", "same_text_as": 4}
    assert len(run("--journal", "--data-dir", "room-25").splitlines()) == 25
    print("Three samples opened. Lookup missed after 3, matched after 19. Both drafts visible after 25.")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("Use python scripts/check_binary.py PATH_TO_AGENTYOU without -O")
    with TemporaryDirectory() as directory:
        check(Path(sys.argv[1]).resolve(strict=True), Path(directory))
