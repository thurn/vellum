"""Read the discovery context that Ignite hashes with a stage's listing."""

from __future__ import annotations

import json
import os
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any


@dataclass(frozen=True)
class History:
    failed: frozenset[str] = frozenset()
    scores: dict[str, float] = field(default_factory=dict)
    paths: frozenset[str] = frozenset()
    required: frozenset[str] = frozenset()
    known: bool = False
    supplied_paths: bool = False


def read() -> History:
    path = os.environ.get("IGNITE_STAGE_HISTORY")
    if not path:
        return History()
    raw: dict[str, Any] = json.loads(Path(path).read_text())

    def names(key: str) -> frozenset[str]:
        items = raw.get(key, [])
        if not isinstance(items, list) or not all(isinstance(x, str) for x in items):
            raise ValueError(f"Expected a list of names for {key}")
        return frozenset(items)

    return History(
        names("failed_30d"),
        {key: float(value) for key, value in raw.get("scores", {}).items()},
        names("changed_paths"),
        names("required"),
        "failed_30d" in raw,
        "changed_paths" in raw,
    )
