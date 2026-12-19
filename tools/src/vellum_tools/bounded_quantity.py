"""The bounded-quantity check: the AI's scores read game numbers only through the bound.

In the `Large` layout a power, a life total or a count of counters can be any 64-bit number.
`vellum_search` builds its scores from them with plain integer arithmetic, which panics on
overflow in a debug build: one product of a loyalty count and a weight did, in a game whose
planeswalkers had more counters than an `i32` holds. `vellum_search::bounded` clamps every such
number to a range in which that arithmetic cannot overflow, through `Quantity::quantity` and
`Quantity::quantity_i64`. This check refuses the conversions that keep the full value
(`Number::to_i64`, `to_i32_saturating` and the others below) in the crate's code outside
`bounded.rs` and its tests, so a new score cannot read a number past the bound.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

from . import paths

SCANNED = ("engine/crates/vellum_search/src",)
# The one module that implements the bound.
EXEMPT_FILE = "bounded.rs"
NAMED: re.Pattern[str] = re.compile(
    r"\b(to_i64|to_i32_saturating|to_i16_saturating|to_i8_saturating|to_u64|to_u32_saturating)\b"
)
ADVICE = (
    "read a game number through `crate::bounded::Quantity` (`.quantity()`, or "
    "`.quantity_i64()` for `i64` arithmetic), which clamps it so the score's arithmetic "
    "cannot overflow in a Large game"
)


def exempt(rel: str) -> bool:
    """The bound's own module and tests, which build huge numbers on purpose."""
    parts = rel.split("/")
    return parts[-1] in (EXEMPT_FILE, "tests.rs") or "tests" in parts[:-1]


def check(root: Path) -> list[str]:
    """Each line of `vellum_search` code under `root` that reads a number past the bound."""
    found = []
    for directory in SCANNED:
        base = root / directory
        for path in sorted(base.rglob("*.rs")) if base.is_dir() else []:
            rel = path.relative_to(root).as_posix()
            if exempt(rel):
                continue
            for number, line in enumerate(path.read_text().splitlines(), 1):
                if NAMED.search(line.split("//", 1)[0]):
                    found.append(
                        f"{rel}:{number}: reads a number past the bound: {ADVICE}"
                    )
    return found


def step(*_args: str) -> int:
    """The `bounded-quantity` check."""
    found = check(paths.REPO)
    for line in found:
        print(f"bounded-quantity: {line}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(step(*sys.argv[1:]))
