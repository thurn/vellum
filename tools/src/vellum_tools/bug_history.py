"""Refuse a repeated entry in the bug history, `docs/bugs.md`.

The `bug-history` merge driver (`bug_history_merge.py`) merges whole entries, but an entry
can still be left twice: by a clone that has not registered the driver, by a conflict resolved
by hand, or by an entry pasted twice. So no entry may equal another, or be the beginning of
another, once wrapped lines are joined.
"""

from __future__ import annotations

from pathlib import Path

HISTORY = "docs/bugs.md"


def entries(text: str) -> list[tuple[int, str]]:
    """Each top-level `- ` entry as its line number and its words joined by single spaces."""
    lines = text.splitlines()
    starts = [i for i, line in enumerate(lines) if line.startswith("- ")]
    return [
        (start + 1, " ".join(" ".join(lines[start:end]).split()))
        for start, end in zip(starts, [*starts[1:], len(lines)])
    ]


def check(root: Path) -> list[str]:
    path = root / HISTORY
    if not path.is_file():
        return []
    # In sorted order, an entry that begins any other entry also begins the one after it.
    ordered = sorted((text, line) for line, text in entries(path.read_text()))
    found = []
    for (text, line), (longer, other) in zip(ordered, ordered[1:]):
        if longer.startswith(text):
            kind = "repeats" if longer == text else "is a cut-off copy of"
            found.append(
                (line, f"{HISTORY}:{line}: this entry {kind} the one at line {other}")
            )
    return [message for _, message in sorted(found)]
