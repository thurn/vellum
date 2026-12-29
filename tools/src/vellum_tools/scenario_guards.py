"""The scenario-guards check: a card file's test scenarios are compiled only by tests and tools.

A card file ends with its scenarios, in `pub mod scenarios`, under
`#[cfg(feature = "scenarios")]`. The app is built without that feature. A card that leaves the
line out still passes every test and clippy, which turn the feature on, and then stops the
release build, because the scenario types its module uses do not exist there.

The check fails when a card file declares `mod scenarios` and none of the attributes directly
above it is that line.
"""

from __future__ import annotations

import re
from collections.abc import Sequence
from pathlib import Path

CARDS = "engine/cards"
GUARD = '#[cfg(feature = "scenarios")]'
MODULE: re.Pattern[str] = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+scenarios\b")


def unguarded_lines(text: str) -> list[int]:
    """The number of each line that declares `mod scenarios` without the guard above it. Other
    attributes, comments and blank lines may stand between the two."""
    lines = text.splitlines()
    found: list[int] = []
    for index, line in enumerate(lines):
        if not MODULE.match(line):
            continue
        for above in reversed(lines[:index]):
            stripped = above.strip()
            if stripped == GUARD:
                break
            if stripped and not stripped.startswith(("#[", "//")):
                found.append(index + 1)
                break
        else:
            found.append(index + 1)
    return found


def _is_card_file(rel: str) -> bool:
    parts = rel.split("/")
    return (
        len(parts) == 5
        and parts[0] == "engine"
        and parts[1] == "cards"
        and rel.endswith(".rs")
    )


def check(root: Path, only: Sequence[str] | None = None) -> list[str]:
    if only is None:
        paths_to_scan = sorted((root / CARDS).glob("*/*/*.rs"))
    else:
        paths_to_scan = [
            root / rel
            for rel in sorted(set(only))
            if _is_card_file(rel) and (root / rel).is_file()
        ]
    return [
        f"{path.relative_to(root).as_posix()}:{number}: put `{GUARD}` on the line above "
        "`mod scenarios`: without it the installer's build compiles the card's tests and fails"
        for path in paths_to_scan
        for number in unguarded_lines(path.read_text(encoding="utf-8"))
    ]
