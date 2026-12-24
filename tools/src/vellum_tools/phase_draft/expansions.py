"""Recognize the extra rules Phase emits alongside printed keywords.

The keyword reader supplies the rule. Remove only an exact second copy, so
a different cost, timing, target or modification still reaches the readers.
"""

from __future__ import annotations

from typing import cast

from .keywords_params import FIXED_ONE, SPELL
from .node import Json, items

SELF: Json = {"type": "SelfRef"}
YOU: Json = {"type": "Controller"}
SACRIFICE: Json = {
    **SPELL,
    "effect": {"type": "Sacrifice", "target": SELF, "count": FIXED_ONE},
}
UPKEEP: Json = {
    "valid_card": None,
    "origin": None,
    "destination": None,
    "trigger_zones": [],
    "phase": "Upkeep",
    "optional": False,
    "damage_kind": "Any",
    "secondary": False,
    "valid_target": YOU,
    "valid_source": None,
    "constraint": None,
    "batched": False,
}


# CR 715.3a: "Each Saga without read ahead has the intrinsic ability 'This Saga enters with
# a lore counter on it.'" The rules engine applies it to every Saga.
SAGA_ENTERS: Json = {
    "event": "Moved",
    "execute": {
        **SPELL,
        "effect": {
            "type": "PutCounter",
            "counter_type": "lore",
            "count": FIXED_ONE,
            "target": SELF,
        },
    },
    "mode": {"type": "Mandatory"},
    "valid_card": SELF,
    "description": "Saga ETB lore counter",
    "condition": None,
}


def graveyard_copy(cost: object, eternalize: bool) -> Json:
    modifications: list[Json] = [
        {"type": "SetColor", "colors": ["Black" if eternalize else "White"]}
    ]
    if eternalize:
        modifications.extend(
            [{"type": "SetPower", "value": 4}, {"type": "SetToughness", "value": 4}]
        )
    modifications.extend(
        [{"type": "RemoveManaCost"}, {"type": "AddSubtype", "subtype": "Zombie"}]
    )
    return {
        **SPELL,
        "kind": "Activated",
        "activation_zone": "Graveyard",
        "activation_restrictions": [{"type": "AsSorcery"}],
        "cost": {
            "type": "Composite",
            "costs": [
                {"type": "Mana", "cost": cost},
                {"type": "Exile", "count": 1, "zone": "Graveyard", "filter": SELF},
            ],
        },
        "effect": {
            "type": "CopyTokenOf",
            "target": SELF,
            "tapped": False,
            "enters_attacking": False,
            "count": FIXED_ONE,
            "additional_modifications": modifications,
        },
    }


def bloodthirst(count: int) -> Json:
    counters = "counter" if count == 1 else "counters"
    return {
        "event": "Moved",
        "mode": {"type": "Mandatory"},
        "valid_card": SELF,
        "condition": {"type": "OpponentDamagedThisTurn"},
        "execute": {
            **SPELL,
            "effect": {
                "type": "PutCounter",
                "counter_type": "P1P1",
                "count": {"type": "Fixed", "value": count},
                "target": SELF,
            },
            "description": f"This permanent enters with {count} +1/+1 {counters} on it",
        },
    }


def cumulative(payment: object) -> Json:
    cost = {"type": "PerCounter", "counter": "age", "target": SELF, "base": payment}
    return {
        **UPKEEP,
        "mode": "PayCumulativeUpkeep",
        "condition": {"type": "SourceInZone", "zone": "Battlefield"},
        "execute": {
            **SPELL,
            "effect": {
                "type": "PutCounter",
                "counter_type": "age",
                "count": FIXED_ONE,
                "target": SELF,
            },
            "sub_ability": {**SACRIFICE, "unless_pay": {"cost": cost, "payer": YOU}},
        },
    }


def remove(entry: Json, field: str, expected: Json) -> None:
    nodes = cast(list[Json], entry.get(field, []))
    for index, node in enumerate(nodes):
        # The description of a generated rule cites its rule number.
        if str(node.get("description")).startswith("CR "):
            node = {k: v for k, v in node.items() if k != "description"}
        if node == expected:
            del nodes[index]
            return


def consume(entry: Json) -> None:
    card_type = entry.get("card_type")
    if isinstance(card_type, dict) and "Saga" in items(
        cast(Json, card_type).get("subtypes", [])
    ):
        remove(entry, "replacements", SAGA_ENTERS)
    for value in cast(list[object], entry.get("keywords", [])):
        if value == "Devoid":
            remove(
                entry,
                "static_abilities",
                {
                    "mode": "Continuous",
                    "affected": SELF,
                    "modifications": [{"type": "SetColor", "colors": []}],
                    "condition": None,
                    "affected_zone": None,
                    "effect_zone": None,
                    "active_zones": [],
                    "characteristic_defining": True,
                    "description": None,
                },
            )
        if not isinstance(value, dict) or len(value) != 1:
            continue
        key, cost = next(iter(cast(Json, value).items()))
        if key in ("Embalm", "Eternalize"):
            remove(entry, "abilities", graveyard_copy(cost, key == "Eternalize"))
        elif key == "Plot":
            remove(
                entry,
                "abilities",
                {
                    **SPELL,
                    "kind": "Activated",
                    "effect": {
                        "type": "GrantCastingPermission",
                        "permission": {"type": "Plotted", "turn_plotted": 0},
                        "target": SELF,
                    },
                    "cost": {
                        "type": "Composite",
                        "costs": [
                            {"type": "Mana", "cost": cost},
                            {
                                "type": "Exile",
                                "count": 1,
                                "zone": "Hand",
                                "filter": SELF,
                            },
                        ],
                    },
                    "activation_restrictions": [{"type": "AsSorcery"}],
                    "activation_zone": "Hand",
                },
            )
        elif key == "Megamorph":
            remove(
                entry,
                "replacements",
                {
                    "event": "TurnFaceUp",
                    "execute": {
                        **SPELL,
                        "effect": {
                            "type": "PutCounter",
                            "counter_type": "P1P1",
                            "count": FIXED_ONE,
                            "target": SELF,
                        },
                        "description": "Put a +1/+1 counter on it (its megamorph cost was paid)",
                    },
                    "mode": {"type": "Mandatory"},
                    "valid_card": SELF,
                    "description": None,
                    "condition": {
                        "type": "TurnUpCostSourcePaid",
                        "source": "Megamorph",
                    },
                },
            )
        elif key == "Bloodthirst" and type(cost) is int:
            remove(entry, "replacements", bloodthirst(cost))
        elif key == "Echo":
            remove(
                entry,
                "triggers",
                {
                    **UPKEEP,
                    "mode": "PayEcho",
                    "condition": {"type": "EchoDue"},
                    "execute": SACRIFICE,
                    "unless_pay": {
                        "cost": {"type": "Mana", "cost": cost},
                        "payer": YOU,
                    },
                },
            )
        elif key == "CumulativeUpkeep" and isinstance(cost, dict):
            remove(entry, "triggers", cumulative(cost))
