"""The abilities Phase lists, without a description, beside the keyword that stands for
them: unearth, encore, suspend, reconfigure and changeling.

The face's own keyword reader writes each of these abilities, so a node is dropped only
when it is exactly the one that the keyword's parameter spells out. A node that differs in
any field stays, and is rejected for its missing description.
"""

from __future__ import annotations

from ..build import Drop
from ..keywords_params import SPELL, activated, only
from ..node import Json
from ..registry import KEYWORD_EXPANSIONS
from . import b14_words

SELF: Json = {"type": "SelfRef"}


def move(origin: str, destination: str) -> Json:
    return {
        "type": "ChangeZone",
        "origin": origin,
        "destination": destination,
        "target": SELF,
        "owner_library": False,
        "enter_transformed": False,
        "enter_tapped": False,
        "enters_attacking": False,
    }


def step(effect: Json, **extra: object) -> Json:
    return {**SPELL, "effect": effect, **extra}


def mana_of(cost: object) -> Json:
    return {"type": "Mana", "cost": cost}


def unearth(value: object) -> list[Drop]:
    """CR 702.84a: return it, it gains haste, exile it at the next end step or instead of
    letting it leave the battlefield."""
    replacement: Json = {
        "type": "AddTargetReplacement",
        "replacement": {
            "event": "Moved",
            "execute": step(move("Battlefield", "Exile")),
            "mode": {"type": "Mandatory"},
            "valid_card": SELF,
            "description": None,
            "condition": None,
            "expiry": {"type": "UntilHostLeavesPlay"},
        },
        "target": SELF,
    }
    delayed: Json = {
        "type": "CreateDelayedTrigger",
        "condition": {"type": "AtNextPhase", "phase": "End"},
        "effect": step(move("Battlefield", "Exile")),
        "uses_tracked_set": False,
    }
    haste: Json = {
        "type": "GenericEffect",
        "static_abilities": [
            {
                "mode": "Continuous",
                "affected": SELF,
                "modifications": [{"type": "AddKeyword", "keyword": "Haste"}],
                "condition": None,
                "affected_zone": None,
                "effect_zone": None,
                "active_zones": [],
                "characteristic_defining": False,
                "description": None,
            }
        ],
        "duration": "Permanent",
        "target": None,
    }
    chain = step(
        haste,
        description="It gains haste.",
        duration="Permanent",
        sub_ability=step(
            delayed,
            description="Exile it at the beginning of the next end step.",
            sub_ability=step(
                replacement,
                description=(
                    "If it would leave the battlefield, exile it instead of putting "
                    "it anywhere else."
                ),
            ),
        ),
    )
    return [
        only(
            activated(
                mana_of(value),
                move("Graveyard", "Battlefield"),
                sub_ability=chain,
                activation_restrictions=[{"type": "AsSorcery"}],
                activation_zone="Graveyard",
            )
        )
    ]


def encore(value: object) -> list[Drop]:
    cost: Json = {
        "type": "Composite",
        "costs": [
            mana_of(value),
            {"type": "Exile", "count": 1, "zone": "Graveyard", "filter": SELF},
        ],
    }
    return [
        only(
            activated(
                cost,
                {"type": "Encore"},
                activation_restrictions=[{"type": "AsSorcery"}],
                activation_zone="Graveyard",
            )
        )
    ]


def suspend(value: object) -> list[Drop]:
    if not isinstance(value, dict):
        return []
    cost: Json = {
        "type": "Composite",
        "costs": [
            mana_of(value.get("cost")),
            {"type": "Exile", "count": 1, "zone": "Hand", "filter": SELF},
        ],
    }
    counters: Json = {
        "type": "PutCounter",
        "counter_type": "time",
        "count": {"type": "Fixed", "value": value.get("count")},
        "target": SELF,
    }
    return [
        only(
            activated(
                cost,
                counters,
                activation_restrictions=[{"type": "MatchesCardCastTiming"}],
                activation_zone="Hand",
            )
        ),
        b14_words.suspend_triggers,
    ]


def reconfigure(value: object) -> list[Drop]:
    attach: Json = {
        "type": "Attach",
        "target": {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": "You",
            "properties": [{"type": "Another"}],
        },
        "selection": {"at_resolution": {}},
    }
    unattach: Json = {
        "type": "UnattachAll",
        "attachment": SELF,
        "target": {"type": "Any"},
    }
    attached: Json = {
        "type": "RequiresCondition",
        "data": {
            "condition": {"type": "SourceAttachedTo", "required_type": "Creature"}
        },
    }
    sorcery: Json = {"type": "AsSorcery"}
    return [
        only(
            activated(mana_of(value), attach, activation_restrictions=[sorcery]),
        ),
        only(
            activated(
                mana_of(value),
                unattach,
                activation_restrictions=[attached, sorcery],
            )
        ),
    ]


def changeling(value: object) -> list[Drop]:
    static: Json = {
        "mode": "Continuous",
        "affected": SELF,
        "modifications": [{"type": "AddAllCreatureTypes"}],
        "condition": None,
        "affected_zone": None,
        "effect_zone": None,
        "active_zones": [],
        "characteristic_defining": True,
    }

    def drop(field: str, raw: Json) -> bool:
        written = {k: v for k, v in raw.items() if k != "description" or v}
        return field == "static_abilities" and written == static

    return [drop]


for _key, _expansion in (
    ("Unearth", unearth),
    ("Encore", encore),
    ("Suspend", suspend),
    ("Reconfigure", reconfigure),
    ("Changeling", changeling),
):
    KEYWORD_EXPANSIONS.register(_key, _expansion)
