"""Counts of opponents and of players' counters (`bridge/b15_opponents.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-opponents.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))
OPPONENTS = "Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[]))"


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


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        ("chittering witch", f"&RAT, {OPPONENTS}, Arrival::NONE"),
        (
            "luxury suite",
            "Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare("
            f"{OPPONENTS}, Comparison::LessThan, Amount::Fixed(2)))",
        ),
        (
            "kalemne, disciple of iroas",
            "Amount::PlayerCounters(Players::You, CounterKind::Experience)",
        ),
        (
            "ezuri, claw of progress",
            "count: Amount::PlayerCounters(Players::You, CounterKind::Experience)",
        ),
        (
            "mycosynth fiend",
            "Amount::PlayerCounters(Players::EachOpponent, CounterKind::Poison)",
        ),
        (
            "strefan, maurer progenitor",
            "Amount::PlayersWho(Players::EachPlayer, "
            "&Condition::LostLifeThisTurn(Players::You))",
        ),
    ),
)
def test_counts_of_players_say_the_vocabulary(card: str, expression: str) -> None:
    assert refusals(CARDS[card]) == []
    assert expression in drafted(CARDS[card])


@pytest.mark.parametrize(
    ("card", "kind"),
    (
        # Each token attacks its own opponent, which a plain count loses.
        ("endless foot assault", "qty:PlayerCount.filter:Opponent@wording"),
        # `Amount::PlayersAttacked` counts one combat, not the turn.
        ("korok, liberated rage", "qty:PlayerCount.filter:OpponentAttacked"),
    ),
)
def test_a_count_without_vocabulary_is_refused(card: str, kind: str) -> None:
    assert kind in refusals(CARDS[card])


@pytest.mark.parametrize(
    ("card", "found"),
    (
        ("chittering witch", '"Opponent"'),
        ("kalemne, disciple of iroas", '"Experience"'),
        ("luxury suite", '"UnlessMultipleOpponents"'),
    ),
)
def test_an_unknown_kind_is_refused(card: str, found: str) -> None:
    text = json.dumps(CARDS[card]).replace(found, '"NoSuchKind"')
    assert refusals(json.loads(text))
