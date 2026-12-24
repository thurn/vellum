"""The names an oracle gives otherwise than Vellum does, from `data/oracle-token-names.json`."""

import json
from functools import cache
from typing import cast

from . import paths


@cache
def renamed(oracle: str) -> dict[str, str]:
    """The oracle's name for each token or designation that it names otherwise."""
    path = paths.REPO / "data" / "oracle-token-names.json"
    return cast("dict[str, dict[str, str]]", json.loads(path.read_text()))[oracle]
