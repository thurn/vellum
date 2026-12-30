"""How many cards the engine plays without a card file, now and over the last month.

A card complete from the card store has no file (store_cards.py), so counting the files under
`engine/cards` misses it. The dashboard's Cards page runs
`python -m vellum_tools.fileless_history <commit>` and adds these numbers to its count of files.

The output is a JSON array, oldest first, of `{"at": <UTC time>, "count": <cards>}`: from `at`
until the next entry, that many cards needed no file. The first entry also stands for every
earlier moment.

The number moves when the engine gains a keyword, because creatures with only that keyword then
need no file. Each entry reads the keywords as they were at its commit. The card store and the
rule itself are the newest ones throughout, so the past is an estimate: a card added to the store
since, or one whose ability `store_cards.py` learned to read since, counts from the start.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from datetime import UTC, datetime
from pathlib import Path

from . import card_store, paths, set_groups, store_cards

DAYS = 31
STORE = "data/card-store.tsv"
# The source that defines the engine's keywords, newest path first: the paths it had before the
# project and its directories were renamed keep the history whole.
KEYWORDS: tuple[str, ...] = (
    store_cards.KEYWORDS_SOURCE_REL,
    "engine/crates/beryl_card/src/characteristics.rs",
    "rust/crates/beryl_card/src/characteristics.rs",
)


def git(repo: Path, *args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=repo, check=True, capture_output=True, encoding="utf-8"
    ).stdout


def keywords_at(repo: Path, commit: str) -> dict[str, str]:
    """The engine's keywords as of `commit`."""
    present = git(repo, "ls-tree", "--name-only", commit, "--", *KEYWORDS).split()
    path = next(path for path in KEYWORDS if path in present)
    return store_cards.keywords_in(git(repo, "show", f"{commit}:{path}"))


def moments(repo: Path, tip: str, days: int) -> list[tuple[int, str]]:
    """The commits up to `tip` that may have changed the keywords in the last `days` days, as
    (time, commit), oldest first, after the commit the period began with."""
    log = ("log", "--first-parent", "--format=%ct %H")
    since = f"--since={days} days ago"
    changed = git(repo, *log, since, tip, "--", *KEYWORDS).split("\n")
    before = git(repo, *log, "-1", f"--before={days} days ago", tip).split("\n")
    lines = [line.split() for line in [*changed, *before] if line]
    return [(int(at), commit) for at, commit in reversed(lines)]


def records_at(repo: Path, tip: str) -> list[tuple[card_store.Json, bool]]:
    """Each card of `tip`'s store, with whether it has a card file there."""
    files = git(repo, "ls-tree", "-r", "--name-only", tip, "--", "engine/cards")
    written = {tuple(Path(file).with_suffix("").parts[-2:]) for file in files.split()}
    with tempfile.TemporaryDirectory() as scratch:
        path = Path(scratch) / "store.tsv"
        path.write_text(git(repo, "show", f"{tip}:{STORE}"), "utf-8", newline="\n")
        with card_store.Store(path) as opened:
            return [
                (
                    record,
                    (
                        set_groups.set_module(str(record["first_set"])),
                        set_groups.card_module(set_groups.file_name(record)),
                    )
                    in written,
                )
                for kind, record in opened
                if kind == "card" and "alias" not in record
            ]


def candidates(
    repo: Path, tip: str, known: dict[str, str]
) -> dict[str, card_store.Json]:
    """The cards of `tip`'s store that need no file under the keywords `known` and have none, by
    name."""
    return {
        str(record["name"]): record
        for record, written in records_at(repo, tip)
        if not written and store_cards.complete(record, known) is not None
    }


def history(repo: Path, tip: str, days: int = DAYS) -> list[dict[str, str | int]]:
    """The entries the module's docstring describes, one per change of the number."""
    known = [(at, keywords_at(repo, commit)) for at, commit in moments(repo, tip, days)]
    if not known:
        known = [(0, keywords_at(repo, tip))]
    ever = {word: name for _, words in known for word, name in words.items()}
    records = candidates(repo, tip, ever).values()
    found: list[dict[str, str | int]] = []
    for at, words in known:
        count = sum(store_cards.complete(r, words) is not None for r in records)
        if not found or found[-1]["count"] != count:
            when = datetime.fromtimestamp(at, UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
            found.append({"at": when, "count": count})
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n")[0])
    parser.add_argument("commit", nargs="?", default="HEAD")
    args = parser.parse_args(argv)
    json.dump(history(paths.REPO, args.commit), sys.stdout)
    print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
