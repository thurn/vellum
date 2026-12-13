"""Phase's stat properties (`CmcGE`, `CmcEQ`, `PowerLE`, ...) read as `Filter::Stat`."""

import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import targets
from vellum_tools.phase_draft.node import Node
from vellum_tools.phase_draft.registry import PROPERTIES

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b1-stat-filter.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def spell(card: str) -> dict[str, object]:
    """The card's first ability."""
    return CARDS[card]["abilities"][0]  # type: ignore[index,return-value]


def target_spec(card: str, description: str | None = None) -> str:
    """The TargetSpec the card's spell effect's target drafts to."""
    ability = spell(card)
    build = phase_draft.Build(description=description or str(ability["description"]))
    effect = ability["effect"]
    return targets.target(effect["target"], build).spec  # type: ignore[index]


def test_repeal_drafts_exactly() -> None:
    assert target_spec("Repeal") == (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Not(&Filter::Types(Types::LAND)), mana_value_is_x()]))"
    )


def test_a_spell_with_mana_value_n_or_greater() -> None:
    assert target_spec("Disdainful Stroke") == (
        "TargetSpec::one(TargetKind::Spell, mana_value_at_least(4))"
    )


def test_spell_snare_compares_equal_to_two() -> None:
    assert target_spec("Spell Snare") == (
        "TargetSpec::one(TargetKind::Spell, mana_value_is(2))"
    )


def test_a_cast_triggers_spell_filter() -> None:
    trigger = CARDS["Angry Rabble"]["triggers"][0]  # type: ignore[index]
    build = phase_draft.Build(description=str(trigger["description"]))  # type: ignore[index]
    # No reader drafts Phase's `SpellCast` trigger yet, so this reads the property alone.
    [prop] = trigger["valid_card"]["properties"]  # type: ignore[index]
    node = Node(prop, "target property")
    assert PROPERTIES.reader(node.take("type"))(node, build) == "mana_value_at_least(4)"
    node.finish()


def test_an_amount_on_a_target_is_rejected() -> None:
    trigger = CARDS["Broodcaller Scourge"]["triggers"][0]  # type: ignore[index]
    build = phase_draft.Build(description=str(trigger["description"]))  # type: ignore[index]
    with pytest.raises(phase_draft.Unsupported) as raised:
        targets.target(trigger["execute"]["effect"]["target"], build)  # type: ignore[index]
    assert raised.value.node_kind == "properties:CmcLE@target-amount"


def test_an_x_that_oracle_text_defines_otherwise_is_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        target_spec(
            "Repeal",
            "Return target nonland permanent with mana value X to its owner's hand,"
            " where X is the number of cards in your hand.",
        )
    assert raised.value.node_kind == "properties:CmcEQ@defined-x"


def test_two_stats_compared_with_x_are_rejected() -> None:
    with pytest.raises(phase_draft.Unsupported) as raised:
        target_spec(
            "Repeal",
            "Return target nonland permanent with mana value X and power X to its"
            " owner's hand.",
        )
    assert raised.value.node_kind == "properties:stat@two-values"
