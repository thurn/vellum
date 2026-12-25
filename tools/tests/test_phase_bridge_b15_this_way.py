"""Counts of what an effect destroyed, exiled, sacrificed or milled
(`bridge/b15_this_way.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-this-way.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    records = cast(list[Json], entry.get("records", []))
    return draft.phase_candidates(
        copy.deepcopy(entry), oracle, context, set(), made_tokens=lambda: records
    )


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def drafted(entry: Json) -> str:
    found = candidates(entry).abilities
    return "\n".join(" ".join((a.ability.builder, *a.ability.effects)) for a in found)


def counted(filtered: str) -> str:
    return f"Amount::Count(&Objects::Matching(&Objects::Those, {filtered}))"


def any_number(filtered: str) -> str:
    return (
        f"choose_any_number(you(), cards_in(Zone::Battlefield, &you(), {filtered}), "
        "Prompt::new(Purpose::Sacrifice)), sacrifice(those())"
    )


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        ("blood money", counted("Filter::Not(&Filter::Token)")),
        (
            "canoptek scarab swarm",
            counted(
                "Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), "
                "Filter::Types(Types::LAND)])"
            ),
        ),
        ("patient rebuilding", counted("Filter::Types(Types::LAND)")),
        ("landslide", any_number("Filter::Subtype(Subtype::Mountain)")),
        ("landslide", "amount: Amount::ThatMany"),
        ("renounce", any_number("Filter::Any")),
        ("renounce", "Amount::Times(2, &Amount::ThatMany)"),
        (
            "crypt incursion",
            "exile(cards_in(Zone::Graveyard, &target_player(), "
            "Filter::Types(Types::CREATURE)))",
        ),
        ("crypt incursion", "Amount::Times(3, &Amount::ThatMany)"),
    ),
)
def test_counts_of_an_earlier_instruction_say_the_vocabulary(
    card: str, expression: str
) -> None:
    assert refusals(CARDS[card]) == []
    assert expression in drafted(CARDS[card])


@pytest.mark.parametrize(
    ("card", "kind"),
    (
        # A copy of each exiled card is not one instruction repeated.
        ("hour of eternity", "qty:FilteredTrackedSetSize@per_object"),
        # "One or more" is not any number.
        ("swashbuckler extraordinaire", "effect:Sacrifice.count@optional"),
        # The draw came between, so `Objects::Those` is the cards drawn.
        ("seasoned pyromancer", "qty:FilteredTrackedSetSize.caused_by"),
    ),
)
def test_a_count_without_vocabulary_is_refused(card: str, kind: str) -> None:
    assert kind in refusals(CARDS[card])


@pytest.mark.parametrize(
    ("card", "found"),
    (("blood money", '"Destroyed"'), ("landslide", '"UpTo"')),
)
def test_an_unknown_kind_is_refused(card: str, found: str) -> None:
    text = json.dumps(CARDS[card]).replace(found, '"NoSuchKind"')
    assert refusals(json.loads(text))
