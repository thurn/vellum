"""A token that a scenario starts with, as each oracle places it.

Forge places one by the name of its token script ("b_2_2_zombie_decayed") and XMage by the
class that makes it (`data/oracle-token-names.json`, "setup"). The script's name is said by
the token's colors, size, subtypes and keywords, read from the card store's record of the
token that a card of the scenario makes. A token no card of the scenario makes, other than a
predefined one, has no one record to read, so it cannot be placed."""

from __future__ import annotations

import json
from collections.abc import Iterable
from pathlib import Path
from typing import cast

from . import card_store, paths

Json = card_store.Json

#: The token scripts of the predefined tokens (CR 111.10) and of the token that empower Jace
#: creates (CR 701.71a), which are the same whatever makes them.
PREDEFINED: dict[str, str] = {
    "Jace Token": "u_empower_jace",
    "Treasure Token": "c_a_treasure_sac",
}

#: XMage's class for each token script, and XMage's names for tokens it names otherwise.
TOKEN_NAMES: Path = paths.REPO / "data" / "oracle-token-names.json"


def script_name(face: Json) -> str | None:
    """Forge's token script for a creature token's face, "g_4_4_beast" or
    "b_2_2_zombie_decayed", or None for a face whose script this cannot name: one with text
    that is more than keywords, or that is not a plain creature."""
    types, _, subtypes = str(face.get("type_line", "")).partition(" \u2014 ")
    if types != "Token Creature" or not subtypes or "power" not in face:
        return None
    text = str(face.get("oracle_text", "")).split(" (")[0]
    keywords = [k.strip().lower() for k in text.split(",") if k.strip()]
    if any(" " in k or "." in k for k in keywords):
        return None
    colors = "".join(cast(list[str], face.get("colors", []))).lower() or "c"
    return "_".join(
        [
            colors,
            str(face["power"]),
            str(face["toughness"]),
            *subtypes.lower().split(),
            *keywords,
        ]
    )


def token_script(store: Path, name: str, cards: Iterable[str]) -> str | None:
    """The token script of the token `name` in a scenario of the cards `cards`, or None where
    they don't make exactly one kind of it."""
    if name in PREDEFINED:
        return PREDEFINED[name]
    with card_store.Store(store) as open_store:
        found = [r for c in dict.fromkeys(cards) if (r := open_store.card(c))]
        made = [t for t in open_store.all_made_by(found) if t["name"] == name]
    scripts = {script_name(cast("list[Json]", t["faces"])[0]) for t in made}
    return scripts.pop() if len(scripts) == 1 else None


def xmage_token_class(script: str) -> str | None:
    """XMage's token class for a token script, where the table has one."""
    table = json.loads(TOKEN_NAMES.read_text(encoding="utf-8"))["setup"]
    return cast("str | None", table.get(script))


def xmage_token(name: str, cards: Iterable[str]) -> str | None:
    """XMage's class for the token `name` that a scenario of the cards `cards` starts
    with."""
    script = token_script(card_store.STORE, name, cards)
    return None if script is None else xmage_token_class(script)
