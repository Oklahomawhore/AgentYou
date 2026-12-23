"""Rebuild a public journal prefix for --fork-from. No model or network."""
import argparse
import hashlib
import json
import sqlite3
from contextlib import closing
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"
# SHA-256 of the source JSON Lines, including the final newline.
SAMPLES = {
    "first-seven": ("lookup-history.json", 7, "36ef366b80f7f3425fb134b9865a8dc31d1bfd94f0a0f4aba31823f841353463"),
    "room-19": ("missed-phrase.json", 19, "263463d5358a578838657b4cef3b70b523fae6d5f7433eaf11f258843565cdbe"),
    "room-25": ("missed-phrase.json", 25, "327f7182690da850177b4a058c0982510c8321a9fba094cd432a98631e87fbee"),
}


def build(directory, sample="first-seven"):
    filename, count, expected = SAMPLES[sample]
    report = json.loads((DOCS / filename).read_bytes())
    turns = report["room"] if "room" in report else report["run"]["turns"]
    inherited = -1
    if sample == "room-25":
        inherited = len(turns)
        turns.extend(map(json.loads, (DOCS / "room-20-25.jsonl").read_bytes().splitlines()))
    lines = [json.dumps(t, ensure_ascii=False, separators=(",", ":")) for t in turns]
    if hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest() != expected:
        raise ValueError("the public run differs from the recorded journal")

    directory.mkdir(mode=0o700)  # Never reuse an existing history.
    with closing(sqlite3.connect(directory / "life.sqlite")) as db, db:
        db.execute("CREATE TABLE point(id INTEGER PRIMARY KEY, origin TEXT, inherited INTEGER)")
        db.execute("INSERT INTO point VALUES(1, '', ?)", (inherited,))
        db.execute("CREATE TABLE turns(id INTEGER PRIMARY KEY, at INTEGER, due INTEGER, "
                   "done INTEGER, entry TEXT)")
        for turn, line in zip(turns[:count], lines):
            db.execute("INSERT INTO turns VALUES(?, ?, ?, 1, ?)",
                       (turn["step"], turn["at"], turn["next_at"], line))


def create(sample):
    try:
        build(Path(sample), sample)
    except FileExistsError:
        raise SystemExit(f"{sample} already exists. Nothing was changed.") from None
    print(f"Created {sample}/life.sqlite. Fork it into a fresh directory.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sample", choices=SAMPLES)
    create(parser.parse_args().sample)
