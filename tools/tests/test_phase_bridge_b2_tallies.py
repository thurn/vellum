"""Turn tallies read from Phase's quantities and their comparisons, with the player taken from
the ability's Oracle text."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import phase_draft
from vellum_tools.phase_draft.amounts import condition
from vellum_tools.phase_draft.registry import GATES

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b2-tallies.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def part(card: str) -> dict[str, object]:
    """The card's one trigger or static ability with a condition."""
    found = [
        p
        for field in ("triggers", "static_abilities")
        for p in CARDS[card][field]  # type: ignore[union-attr]
        if p.get("condition") is not None
    ]
    assert len(found) == 1, card
    return copy.deepcopy(found[0])


def read(card: str, words: str = "") -> str:
    """The `Condition` the card's condition drafts to, read with its own description or
    `words`."""
    found = part(card)
    build = phase_draft.Build(description=words or str(found["description"]))
    return condition(found["condition"], build)


def rejected(card: str, words: str = "") -> str:
    with pytest.raises(phase_draft.Unsupported) as raised:
        read(card, words)
    return raised.value.node_kind


def compare(amount: str, comparison: str, n: int) -> str:
    return f"Condition::Compare({amount}, Comparison::{comparison}, Amount::Fixed({n}))"


def test_you_gained_three_or_more_life() -> None:
    assert read("Silversmote Ghoul") == compare(
        "Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn)", "AtLeast", 3
    )


def test_you_gained_five_or_more_life_at_each_end_step() -> None:
    assert read("Resplendent Angel") == compare(
        "Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn)", "AtLeast", 5
    )


def test_life_gained_by_an_opponent_is_rejected() -> None:
    assert (
        rejected("Silversmote Ghoul", "if an opponent gained 3 or more life this turn")
        == "qty:LifeGainedThisTurn"
    )


def test_no_spells_last_turn_is_every_players_sum() -> None:
    assert read("Afflicted Deserter") == compare(
        "Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn)",
        "Equal",
        0,
    )


def test_a_player_cast_two_or_more_spells_is_the_most_of_any() -> None:
    assert read("Werewolf Ransacker") == compare(
        "Amount::Most(Players::EachPlayer,"
        " &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn))",
        "AtLeast",
        2,
    )


def test_spells_last_turn_in_other_words_are_rejected() -> None:
    assert (
        rejected("Afflicted Deserter", "if you cast no spells last turn")
        == "qty:SpellsCastLastTurn"
    )


def test_you_descended() -> None:
    assert read("Enterprising Scallywag") == compare(
        "Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn)", "AtLeast", 1
    )


def test_an_opponent_descending_is_rejected() -> None:
    assert (
        rejected("Enterprising Scallywag", "if an opponent descended this turn")
        == "qty:DescendedThisTurn"
    )


def test_a_creature_died_counts_every_players_creatures() -> None:
    assert read("Death-Priest of Myrkul") == compare(
        "Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn)",
        "AtLeast",
        1,
    )


def test_a_creature_that_died_under_your_control_is_rejected() -> None:
    assert rejected("Bontu the Glorified") == "qty:CreaturesDiedThisTurn"


def test_you_committed_a_crime() -> None:
    assert read("Nimble Brigand") == compare(
        "Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn)", "AtLeast", 1
    )


def test_an_opponent_lost_life() -> None:
    assert read("Arrogant Outlaw") == compare(
        "Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn)",
        "AtLeast",
        1,
    )


def test_an_unknown_comparator_is_rejected() -> None:
    found = part("Enterprising Scallywag")
    found["condition"]["comparator"] = "NE"  # type: ignore[index]
    build = phase_draft.Build(description=str(found["description"]))
    with pytest.raises(phase_draft.Unsupported) as raised:
        condition(found["condition"], build)
    assert raised.value.node_kind == "condition.comparator"


def test_an_intervening_if_gates_the_trigger() -> None:
    found = part("Enterprising Scallywag")
    build = phase_draft.Build(description=str(found["description"]))
    gate = GATES.reader("QuantityComparison")
    assert gate(
        phase_draft.Node(found["condition"], "condition"),
        build,
        "Ability::triggered(&T)",
    ) == (
        "Ability::triggered(&T).only_if(&"
        + compare(
            "Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn)",
            "AtLeast",
            1,
        )
        + ")"
    )
