"""Wordings of damage triggers that `b1_damage_trigger` reads through this module, and the
batched combat-damage trigger.

- Phase writes the permanent with the ability as `~` or "this <type>" ("this Vehicle"), in
  quotations and under an ability word too, and may say "When". `normalized` reads each as
  "Whenever this creature deals".
- `valid_target: Or` of a player and a planeswalker is `DealtTo::PlayerOrPlaneswalker`. A
  player or a battle has no vocabulary, and nor do "defending player" and "N or more damage
  to a player".
- `DamageDoneOnceByController` is "whenever one or more [creatures you control] deal combat
  damage to a player", `Trigger::combat_damage_batch`. Damage that may be noncombat has no
  vocabulary.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Ability, Build
from ..node import Json, Node, Unsupported
from ..registry import TRIGGERS
from ..targets import filter_of
from ..trigger_events import alternatives, finish

SOURCE: re.Pattern[str] = re.compile(r"^When(?:ever)? (?:~|this \w+) deals? ")
BATCH: re.Pattern[str] = re.compile(
    r"Whenever one or more (?:(?!\bdeals?\b).)+? deal combat damage to a player, "
)
PLAYER: Json = {"type": "Player"}
PLANESWALKER: Json = {
    "type": "Typed",
    "type_filters": ["Planeswalker"],
    "controller": None,
    "properties": [],
}
BATTLE: Json = {**PLANESWALKER, "type_filters": ["Battle"]}


def refuse(kind: str, why: str) -> Unsupported:
    return Unsupported(f"trigger: {why}", kind)


def normalized(description: str) -> str:
    """`description` with the source-side damage trigger's opening said one way."""
    text = SOURCE.sub("Whenever this creature deals ", description)
    return re.sub(r"^When ", "Whenever ", text)


def either_recipient(target: object) -> tuple[str, str, str]:
    """The `DealtTo`, the players and the words of an `Or` recipient."""
    if target == {"type": "Or", "filters": [PLAYER, PLANESWALKER]}:
        return "DealtTo::PlayerOrPlaneswalker", "", "a player or planeswalker"
    battle = target == {"type": "Or", "filters": [PLAYER, BATTLE]}
    raise refuse(
        "DamageDone.valid_target:Or" + (".Battle" if battle else ""),
        "unsupported recipient alternatives",
    )


def creatures(value: object, build: Build) -> str:
    """The filter of the creatures that dealt the damage, each of them yours."""
    filters: list[str] = []
    for branch in alternatives(value, "valid_source"):
        node = Node(branch, "valid_source")
        node.expect("type", "Typed", required=True)
        if (
            not isinstance(branch, dict)
            or cast(Json, branch).get("controller") != "You"
        ):
            raise refuse(
                "trigger:DamageDoneOnceByController.valid_source",
                "creatures that are not yours",
            )
        filters.append(filter_of(node, build))
        node.finish()
    if len(filters) == 1:
        return filters[0]
    return f"Filter::AnyOf(&[{', '.join(filters)}])"


def damage_batch(node: Node, build: Build) -> list[Ability]:
    """ "Whenever one or more creatures you control deal combat damage to a player"."""
    if node.take("damage_kind") != "CombatOnly":
        raise refuse(
            "trigger:DamageDoneOnceByController.damage_kind", "noncombat damage"
        )
    if node.take("valid_target") != PLAYER:
        raise refuse(
            "trigger:DamageDoneOnceByController.valid_target", "another recipient"
        )
    if not BATCH.match(build.description):
        raise refuse(
            "trigger:DamageDoneOnceByController.wording", "unsupported wording"
        )
    filtered = creatures(node.take("valid_source"), build)
    zones = node.take("trigger_zones", ["Battlefield"])
    if zones not in (["Battlefield"], ["Graveyard"]):
        raise refuse(
            "trigger:DamageDoneOnceByController.trigger_zones", "unsupported zones"
        )
    node.expect("batched", True, required=True)
    node.expect("valid_card", None)
    node.expect("origin", None)
    node.expect("destination", None)
    node.expect("phase", None)
    node.expect("secondary", False)
    trigger = f"Trigger::combat_damage_batch({filtered}, Players::EachPlayer)"
    return finish(
        node,
        build,
        f"Ability::triggered(&const {{ {trigger} }})",
        after=".in_graveyard()" if zones == ["Graveyard"] else "",
    )


TRIGGERS.register("DamageDoneOnceByController", damage_batch)
