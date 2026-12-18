"""The reader of Phase's `CantAttackOrBlock` static mode (`bridge/b8_attack_or_block.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import Build, Unsupported

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b8-attack-or-block.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def read(card: str, **changes: object) -> str:
    """The card's first static ability as drafted, with `changes` to the card's fields."""
    entry = {**copy.deepcopy(CARDS[card]), **changes}
    build = Build(
        oracle_lines=str(entry["oracle_text"]).split("\n"),
        card_type=entry["card_type"],
    )
    statics = entry["static_abilities"]
    assert isinstance(statics, list)
    return phase_draft.statics.static(statics[0], build).expression()


def rejection(card: str, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, **changes)
    return raised.value.node_kind


def ban(objects: str) -> str:
    return (
        "Ability::rule_change(&RuleChange { players: Players::You, "
        f"what: Governed::AttackOrBlock({objects}), when: When::Never }})"
    )


def test_an_aura_bans_the_creature_it_enchants() -> None:
    assert read("pacifism") == ban("Objects::AttachedTo")


def test_unless_negates_the_condition_that_lifts_the_ban() -> None:
    another_giant = (
        "Condition::Compare(Amount::Count(&Objects::Other(&Objects::All { "
        "zone: Zone::Battlefield, filter: Filter::All(&[Filter::Subtype(Subtype::Giant), "
        "Filter::Whose(&Players::You)]) })), Comparison::AtLeast, Amount::Fixed(1))"
    )
    assert read("blind-spot giant") == (
        f"{ban('Objects::This')}.only_if(&Condition::Not(&{another_giant}))"
    )


def test_a_word_phase_dropped_is_refused() -> None:
    assert rejection("bonded horncrest") == "CantAttackOrBlock.description"
    assert rejection("arrest") == "CantAttackOrBlock.description"


def test_a_subject_the_card_type_does_not_allow_is_refused() -> None:
    creature = {"supertypes": [], "core_types": ["Creature"], "subtypes": ["Cat"]}
    assert rejection("pacifism", card_type=creature) == "CantAttackOrBlock.subject"


def test_a_condition_without_unless_is_refused() -> None:
    giant = CARDS["blind-spot giant"]["static_abilities"]
    assert isinstance(giant, list)
    pacifism = copy.deepcopy(CARDS["pacifism"]["static_abilities"])
    assert isinstance(pacifism, list)
    pacifism[0]["condition"] = giant[0]["condition"]
    assert (
        rejection("pacifism", static_abilities=pacifism)
        == "CantAttackOrBlock.condition"
    )
