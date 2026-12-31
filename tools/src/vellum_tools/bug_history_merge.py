"""Git merge driver for `docs/bugs.md`, the history of rules engine bugs.

Git's built-in union merge merges line by line. When a landing's `style: format` commit
rewrapped an entry and was then rebased onto another branch's new entry, union kept both the
old lines and the rewrapped lines, so the file collected truncated copies of entries. This
driver merges whole entries instead, and compares them without their line breaks, so a
rewrapped entry is still the same entry.

Git calls it as `bug_history_merge.py %O %A %B %P` (`vellum_tools.merge_drivers` sets that
up). It writes the result into the `%A` file and exits 0. When both sides changed the text of
one entry, or of the introduction, it leaves git's text merge with conflict markers there and
exits 1. Standard library only: git runs it with the system's Python.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from vellum_tools.efficiency_merge import Conflict, merge_arrays

NAME = "bug-history"
# This file, from the worktree's top folder, where git runs merge drivers.
SCRIPT = "tools/src/vellum_tools/bug_history_merge.py"


def unwrapped(text: str) -> str:
    return " ".join(text.split())


def merge(base: str, ours: str, theirs: str) -> str:
    """The merged text of the file from its three versions' texts. Raises `Conflict` when
    both sides changed the introduction or one entry differently."""
    heads: list[str] = []
    keys: list[list[object]] = []
    texts: dict[str, str] = {}
    old: set[str] = set()
    for version in (base, ours, theirs):
        head, *entries = re.split(r"(?m)^(?=- )", version)
        heads.append(head)
        keys.append([unwrapped(entry) for entry in entries])
        for entry in entries:
            key = unwrapped(entry)
            # A side's new wrapping of an entry wins over the base's.
            if key not in texts or entry.rstrip() not in old:
                texts[key] = entry
        if not old:
            old = {entry.rstrip() for entry in entries}
    was, mine, other = heads
    if unwrapped(mine) != unwrapped(was) != unwrapped(other):
        if unwrapped(mine) != unwrapped(other):
            raise Conflict("the introduction")
    head = other if unwrapped(mine) == unwrapped(was) else mine
    entries = [texts[str(key)] for key in merge_arrays(*keys)]
    return (head + "".join(entries)).rstrip("\n") + "\n"


def main(argv: list[str]) -> int:
    """Git's call: `%O %A %B [%P]`."""
    base, ours, theirs = (Path(a) for a in argv[:3])
    shown = argv[3] if len(argv) > 3 else "bugs.md"
    try:
        merged = merge(*(p.read_text(encoding="utf-8") for p in (base, ours, theirs)))
    except Conflict as conflict:
        print(f"{NAME}: both sides changed {conflict} in {shown}", file=sys.stderr)
    else:
        ours.write_text(merged, encoding="utf-8", newline="\n")
        return 0
    labels = [f"{shown} ({side})" for side in ("ours", "base", "theirs")]
    subprocess.run(
        ["git", "merge-file", *(a for label in labels for a in ("-L", label))]
        + [str(ours), str(base), str(theirs)],
        check=False,
    )
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
