"""The choice-position check: an answer built from a candidate's position uses `Choice::at`.

An answer to a decision names its candidate by position (`Choice::Index`, a `u16`). The engine
and the AI built that answer in four ways: `Choice(i as u16)`, and `u16::try_from(i)` followed
by `.expect`, `.unwrap_or(u16::MAX)` or `.ok()?`. A cast wraps a position past `u16::MAX` round
to a different candidate, a legal answer that nobody chose, where the others panic or give an
answer that names nothing. `Choice::at` in `vellum_kernel::decision` is now the one way: a
position that does not fit becomes `u16::MAX`, which no decision's candidates reach, so the
engine refuses the answer. This check refuses the old forms in the engine's crates outside
tests. `vellum_search_frozen`, a frozen copy of an earlier AI kept for comparison, is left as
it was.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

from . import paths

SCANNED = ("engine/crates",)
FROZEN = "engine/crates/vellum_search_frozen/"
RAW: re.Pattern[str] = re.compile(r"\bChoice\((?:\s*u16::try_from\(|[^;]*\bas u16\b)")
ADVICE = (
    "build the answer with `Choice::at(position)`, which turns a position past `u16::MAX` "
    "into an answer the engine refuses instead of wrapping round to another candidate"
)


def exempt(rel: str) -> bool:
    """Tests, which build answers from literal positions, and the frozen AI."""
    parts = rel.split("/")
    return (
        rel.startswith(FROZEN)
        or parts[-1] in ("tests.rs",)
        or parts[-1].endswith("_test.rs")
        or "tests" in parts[:-1]
        or any(part.endswith("_tests") for part in parts)
    )


def check(root: Path) -> list[str]:
    """Each line of engine code under `root` that builds an answer from a raw position."""
    found = []
    for directory in SCANNED:
        base = root / directory
        for path in sorted(base.rglob("*.rs")) if base.is_dir() else []:
            rel = path.relative_to(root).as_posix()
            if exempt(rel):
                continue
            for number, line in enumerate(path.read_text().splitlines(), 1):
                if RAW.search(line.split("//", 1)[0]):
                    found.append(
                        f"{rel}:{number}: builds a Choice from a raw position: {ADVICE}"
                    )
    return found


def step(*_args: str) -> int:
    """The `choice-position` check."""
    found = check(paths.REPO)
    for line in found:
        print(f"choice-position: {line}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(step(*sys.argv[1:]))
