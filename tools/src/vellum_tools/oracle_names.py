"""The names an oracle gives otherwise than Vellum does, from `data/oracle-token-names.json`."""

import json
import unicodedata
from functools import cache
from typing import cast

from . import paths


def xmage_spelling(text: str) -> str:
    """`text` as XMage spells it: accents dropped and Æ written Ae, so `Dandân` is `Dandan`
    (XMage's set files and card classes are ASCII), and the saltillo (꞉) left out, so
    `Ratonhnhaké꞉ton` is `Ratonhnhaketon`. Other characters stay."""
    # An export spells hundreds of thousands of names, nearly all ASCII already.
    if text.isascii():
        return text
    spelled = text.replace("Æ", "Ae").replace("æ", "ae").replace("\ua789", "")
    folded = unicodedata.normalize("NFKD", spelled)
    return "".join(c for c in folded if not unicodedata.combining(c))


def forge_spelling(text: str) -> str:
    """`text` with card names as Forge writes them: a colon for the saltillo (꞉) of
    `Ratonhnhaké꞉ton`, and its own capitals for a card the store prints in others."""
    text = text.replace("\ua789", ":")
    for name, forge_name in renamed("forge_cards").items():
        text = text.replace(name, forge_name)
    return text


@cache
def renamed(oracle: str) -> dict[str, str]:
    """The oracle's name for each token or designation that it names otherwise."""
    path = paths.REPO / "data" / "oracle-token-names.json"
    return cast("dict[str, dict[str, str]]", json.loads(path.read_text()))[oracle]
