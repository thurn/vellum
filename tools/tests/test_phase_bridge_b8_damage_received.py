"""The reader of Phase's `DamageReceived` trigger (`bridge/b8_damage_received.py`), fed
Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers
from vellum_tools.phase_draft.build import Ability

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b8-damage-received.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def read(card: str, plain: bool = False) -> list[Ability]:
    """The card's drafted trigger. With `plain`, its effect is replaced by Pious Warrior's
    ("you gain that much life"), so that a test of the trigger's shape does not depend on
    whether the card's own effect has a reader."""
    entry = CARDS[card]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    node = copy.deepcopy(nodes[0])
    assert isinstance(node, dict)
    if plain:
        warrior = cast(list[dict[str, object]], CARDS["pious warrior"]["triggers"])
        node["execute"] = copy.deepcopy(warrior[0]["execute"])
        node["optional"] = False
    return list(triggers.abilities(node, build))


def head(card: str) -> str:
    (drafted,) = read(card, plain=card != "boros reckoner")
    return drafted.builder


def rejection(card: str) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card)
    return raised.value.node_kind


def test_this_creature_is_dealt_damage() -> None:
    assert head("boros reckoner") == "Ability::triggered(&Trigger::IS_DEALT_DAMAGE)"


def test_this_creature_is_dealt_combat_damage() -> None:
    assert head("pious warrior") == (
        "Ability::triggered(&Trigger::is_dealt_damage(vellum_card::Subject::This, true))"
    )


def test_enchanted_creature_is_dealt_damage() -> None:
    assert head("binding agony") == (
        "Ability::triggered(&Trigger::is_dealt_damage("
        "vellum_card::Subject::AttachedTo, false))"
    )


def test_you_are_dealt_damage() -> None:
    assert head("angelheart vial") == (
        "Ability::triggered(&Trigger::player_dealt_damage(Players::You, false))"
    )


def test_you_are_dealt_combat_damage() -> None:
    assert head("contested game ball") == (
        "Ability::triggered(&Trigger::player_dealt_damage(Players::You, true))"
    )


def test_a_creature_you_control_is_dealt_damage() -> None:
    assert head("rite of passage").startswith(
        "Ability::triggered(&Trigger::is_dealt_damage(vellum_card::Subject::A("
    )


def test_noncombat_damage_only_is_rejected() -> None:
    assert rejection("chandra's spitfire") == "DamageReceived.damage_kind"


def test_a_damage_source_the_json_dropped_is_rejected() -> None:
    assert rejection("chandra's phoenix") == "DamageReceived.wording"
