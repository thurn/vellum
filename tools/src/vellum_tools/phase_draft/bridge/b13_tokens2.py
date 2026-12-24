"""What a token's maker and the instructions after it say about the token.

- "Create a 0/0 Fractal. Put three +1/+1 counters on it": Phase's `LastCreated` target is
  the outcome of the creating instruction, `those()`. It is read only right after the link
  that created the tokens, since `those()` is the outcome of the instruction before. A
  delayed ability would have to carry the tokens to a later time: this module refuses it,
  and `b13_delayed` reads the instructions it knows.
- "Its controller creates ...": see `b13_token_owner`.
- Eldrazi Spawn and Scion tokens: the shared static has the mana ability that Phase
  spells out in `static_abilities`.
- The token keywords changeling, infect and shroud, which have `Keywords` constants.
"""

from __future__ import annotations

import json
from typing import cast

from ..build import Build, Target
from ..node import Node, Unsupported
from ..registry import EFFECTS, TARGETS, Reader
from ..target_counts import TargetCounts
from . import b5_arrival

KEY = "LastCreated"
# The effects whose outcome is the permanents they put onto the battlefield.
CREATING: frozenset[str] = frozenset({"Token", "CopyTokenOf", "ManifestDread"})
# The only abilities a shared Eldrazi token has: "Sacrifice this token: Add {C}."
SACRIFICE_FOR_MANA: dict[str, object] = {
    "type": "GrantAbility",
    "definition": {
        "kind": "Activated",
        "effect": {
            "type": "Mana",
            "produced": {"type": "Colorless", "count": {"type": "Fixed", "value": 1}},
        },
        "cost": {"type": "Sacrifice", "target": {"type": "SelfRef"}, "count": 1},
    },
}


def last_created(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
    if up_to or not build.links or build.links[-1][0] not in CREATING:
        raise Unsupported(
            "target: LastCreated not right after the instruction that creates",
            "target:LastCreated@link",
        )
    return Target(objects="those()", kind="Permanent")


def is_mana_grant(entry: object) -> bool:
    """Whether a `static_abilities` entry is exactly the shared tokens' mana ability."""
    if not isinstance(entry, dict):
        return False
    node = cast(dict[str, object], entry)
    modifications = node.get("modifications")
    if (
        node.get("mode") != "Continuous"
        or node.get("affected") != {"type": "SelfRef"}
        or node.get("condition") is not None
        or not isinstance(modifications, list)
        or len(cast(list[object], modifications)) != 1
    ):
        return False
    granted = cast(list[object], modifications)[0]
    if not isinstance(granted, dict):
        return False
    definition = cast(dict[str, object], granted).get("definition")
    if not isinstance(definition, dict):
        return False
    wanted = cast(dict[str, object], SACRIFICE_FOR_MANA["definition"])
    ability = cast(dict[str, object], definition)
    return (
        cast(dict[str, object], granted).get("type") == "GrantAbility"
        and all(ability.get(key) == value for key, value in wanted.items())
        and ability.get("sub_ability") is None
        and ability.get("condition") is None
    )


def shared_token(code: Node) -> None:
    """Consumes the mana ability of an Eldrazi Spawn or Scion."""
    entries = code.fields.get("static_abilities")
    if (
        code.fields.get("name") in b5_arrival.SHARED
        and isinstance(entries, list)
        and len(cast(list[object], entries)) == 1
        and is_mana_grant(cast(list[object], entries)[0])
    ):
        code.take("static_abilities")


token_before: Reader = EFFECTS.reader("Token")


def token(code: Node, build: Build) -> str:
    shared_token(code)
    return token_before(code, build)


delayed_before: Reader = EFFECTS.reader("CreateDelayedTrigger")


def create_delayed(code: Node, build: Build) -> str:
    if f'"{KEY}"' in json.dumps(code.fields.get("effect")):
        raise Unsupported(
            "CreateDelayedTrigger.effect: names what the ability created",
            "CreateDelayedTrigger.effect@carried",
        )
    return delayed_before(code, build)


b5_arrival.SIMPLE_KEYWORDS.update(
    {word: word.upper() for word in ("changeling", "infect", "shroud")}
)
TARGETS.register(KEY, last_created)
EFFECTS.readers["Token"] = token
EFFECTS.readers["CreateDelayedTrigger"] = create_delayed
