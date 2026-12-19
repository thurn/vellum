"""The banned check: no randomly seeded hashing, clocks, or hidden global state in the
engine crates (architecture §14).
"""

from __future__ import annotations

import json
import sys
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

from . import paths

POLICY = "data/engine-banned.json"


@dataclass(frozen=True)
class Policy:
    directories: tuple[str, ...]
    banned: tuple[str, ...]
    exempt: tuple[tuple[str, str], ...]


def load_policy(root: Path) -> Policy:
    """Load the banned-names policy from `root / POLICY`."""
    data = json.loads((root / POLICY).read_text(encoding="utf-8"))
    return Policy(
        directories=tuple(data["directories"]),
        banned=tuple(data["banned"]),
        exempt=tuple((entry["path"], entry["name"]) for entry in data["exempt"]),
    )


DIRECTORIES: tuple[str, ...] = load_policy(paths.REPO).directories


def is_exempt(rel: str, name: str, exempt: Sequence[tuple[str, str]]) -> bool:
    """Whether `rel` is allowed to use `name`, matching `Path::ends_with` on path segments."""
    return any(
        allowed == name and (rel == suffix or rel.endswith(f"/{suffix}"))
        for suffix, allowed in exempt
    )


def check(root: Path) -> list[str]:
    """Each banned name used in the engine crates under `root`, outside its exemptions."""
    policy = load_policy(root)
    found: list[str] = []
    for directory in policy.directories:
        base = root / directory
        for path in sorted(base.rglob("*.rs")) if base.is_dir() else []:
            rel = path.relative_to(root).as_posix()
            text = path.read_text(encoding="utf-8")
            for name in policy.banned:
                if name in text and not is_exempt(rel, name, policy.exempt):
                    line = text.count("\n", 0, text.index(name)) + 1
                    found.append(f"{rel}:{line}: uses banned `{name}`")
    return found


def step(*_args: str) -> int:
    """The `banned` check."""
    found = check(paths.REPO)
    for line in found:
        print(f"banned: {line}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(step(*sys.argv[1:]))
