"""The names an oracle gives otherwise than Vellum does, from `data/oracle-token-names.json`."""

import json
import unicodedata
from functools import cache
from typing import cast

from . import paths


def xmage_spelling(text: str) -> str:
    """`text` as XMage spells it: accents dropped and Æ written Ae, so `Dandân` is `Dandan`
    (XMage's set files and card classes are ASCII). Other characters stay."""
    folded = unicodedata.normalize("NFKD", text.replace("Æ", "Ae").replace("æ", "ae"))
    return "".join(c for c in folded if not unicodedata.combining(c))


@cache
def renamed(oracle: str) -> dict[str, str]:
    """The oracle's name for each token or designation that it names otherwise."""
    path = paths.REPO / "data" / "oracle-token-names.json"
    return cast("dict[str, dict[str, str]]", json.loads(path.read_text()))[oracle]
