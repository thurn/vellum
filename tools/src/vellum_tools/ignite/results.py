"""The result lines that the adapters of `rest.py` and `ignite_workspace.py` write."""

from __future__ import annotations

import json
from collections.abc import Iterable
from pathlib import Path
from typing import Any

# The longest message a result carries.
MESSAGE_LIMIT = 300


def clip(text: str) -> str:
    text = " ".join(text.split())
    return text if len(text) <= MESSAGE_LIMIT else text[: MESSAGE_LIMIT - 1] + "…"


def tail(output: str, lines: int = 12) -> str:
    return clip(" ".join(output.strip().splitlines()[-lines:]))


def append(results: Path, lines: Iterable[dict[str, Any]]) -> None:
    with results.open("a") as out:
        for line in lines:
            out.write(json.dumps(line) + "\n")
