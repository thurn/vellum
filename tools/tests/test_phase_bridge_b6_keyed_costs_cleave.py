"""Phase's cleave: the keyed option and the spell's two texts, with and without the
bracketed words."""

import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft import keywords

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b6-keyed-costs-cleave.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def split(card: str) -> tuple[phase_draft.Build, list[dict[str, object]]]:
    """The card's cleave keyword read into a build, and the nodes its split makes of the
    card's first ability."""
    build = phase_draft.Build()
    (entry,) = CARDS[card]["keywords"]  # type: ignore[misc]
    assert keywords.keyword(entry, build) is None
    (rewrite,) = build.splits
    raw = CARDS[card]["abilities"][0]  # type: ignore[index]
    nodes = rewrite("abilities", raw)
    assert nodes is not None
    return build, nodes


def target(node: dict[str, object]) -> dict[str, object]:
    return node["effect"]["target"]  # type: ignore[index, return-value]


def rejected(card: str) -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        split(card)
    return raised.value.node_kind


def test_cleave_is_a_rewritten_option_naming_the_second_ability() -> None:
    build, _ = split("Path of Peril")
    assert build.casting == ['CastingOption::cleave(mana("{4}{W}{B}"), 1)']


def test_with_mana_value_n_or_less_adds_phase_s_property_to_the_first_text() -> None:
    _, (bracketed, cleaved) = split("Path of Peril")
    assert target(bracketed)["properties"] == [
        {"type": "CmcLE", "value": {"type": "Fixed", "value": 2}}
    ]
    assert target(cleaved)["properties"] == []


def test_you_control_filters_only_the_first_text() -> None:
    build, nodes = split("Alchemist's Retrieval")
    drafted = [phase_draft.ability(node, build).expression() for node in nodes]
    assert drafted == [
        "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Not(&Filter::Types(Types::LAND)), Filter::Whose(&Players::You)])))"
        ".effect(&return_to_hand(target()))",
        "Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, "
        "Filter::Not(&Filter::Types(Types::LAND))))"
        ".effect(&return_to_hand(target()))",
    ]


def test_a_target_phase_wrote_without_its_type_is_rejected() -> None:
    # Phase drops "creature" from "Destroy target [attacking] creature."
    assert rejected("Fierce Retribution") == "keyword:Cleave.bracket"


def test_two_bracketed_spans_are_rejected() -> None:
    assert rejected("Dig Up") == "keyword:Cleave.bracket"


def test_bracketed_words_about_a_chosen_card_are_rejected() -> None:
    # Dread Fugue's span is about the card chosen from the hand, not the effect's target.
    assert rejected("Dread Fugue") == "keyword:Cleave.bracket"


def test_bracketed_words_with_no_phase_property_are_rejected() -> None:
    assert rejected("Wash Away") == "keyword:Cleave.bracket"
