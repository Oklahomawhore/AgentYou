"""Build the public seven-turn sample for --fork-from. No model or network."""
import hashlib
import json
import sqlite3
from contextlib import closing
from pathlib import Path

REPORT = Path(__file__).resolve().parents[1] / "docs" / "lookup-history.json"
# Hash of the eight original JSON Lines, including the final newline.
JOURNAL = "36ef366b80f7f3425fb134b9865a8dc31d1bfd94f0a0f4aba31823f841353463"


def build(directory):
    turns = json.loads(REPORT.read_bytes())["run"]["turns"]
    lines = [json.dumps(t, ensure_ascii=False, separators=(",", ":")) for t in turns]
    if hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest() != JOURNAL:
        raise ValueError("the public run differs from the recorded journal")

    directory.mkdir(mode=0o700)  # Never reuse an existing history.
    with closing(sqlite3.connect(directory / "life.sqlite")) as db, db:
        db.execute("CREATE TABLE point(id INTEGER PRIMARY KEY, origin TEXT, inherited INTEGER)")
        db.execute("INSERT INTO point VALUES(1, '', -1)")
        db.execute("CREATE TABLE turns(id INTEGER PRIMARY KEY, at INTEGER, due INTEGER, "
                   "done INTEGER, entry TEXT)")
        for turn, line in zip(turns[:7], lines):
            db.execute("INSERT INTO turns VALUES(?, ?, ?, 1, ?)",
                       (turn["step"], turn["at"], turn["next_at"], line))


if __name__ == "__main__":
    try:
        build(Path("first-seven"))
    except FileExistsError:
        raise SystemExit("first-seven already exists. Nothing was changed.") from None
    print("Created first-seven/life.sqlite. Fork it into a fresh directory.")
