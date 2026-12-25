"""What changed zones this turn, counted or found by a filter, read from real Phase JSON."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b15-zone-tallies.json"
)
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))
CREATURE = "Filter::Types(Types::CREATURE)"


def moves(players: str, counted: str) -> str:
    return (
        f"Amount::Tally({players}, Tally::ZoneMoves(ZoneMoves::{counted}), "
        "Span::ThisTurn)"
    )


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set())


def refusals(entry: Json) -> list[str]:
    return [clause.node_kind or clause.reason for clause in candidates(entry).rejected]


def drafted(entry: Json) -> str:
    found = candidates(entry)
    abilities = [
        " ".join([a.ability.builder, *a.ability.effects] + list(a.ability.targets))
        for a in found.abilities
    ]
    return "\n".join([*found.build.statics, *abilities])


def changed(card: str, old: str, new: str) -> Json:
    """The card with `old` replaced by `new` everywhere in its JSON."""
    text = json.dumps(CARDS[card])
    assert old in text
    return json.loads(text.replace(old, new))


@pytest.mark.parametrize(
    ("card", "expression"),
    (
        (
            "caller of the claw",
            moves(
                "Players::You",
                f"put_into_graveyard(&Filter::All(&[{CREATURE}, "
                "Filter::Not(&Filter::Token)]), Some(Zone::Battlefield))",
            ),
        ),
        (
            "asmira, holy avenger",
            moves(
                "Players::You",
                f"put_into_graveyard(&{CREATURE}, Some(Zone::Battlefield))",
            ),
        ),
        (
            "cult conscript",
            moves(
                "Players::You",
                f"died(&Filter::All(&[{CREATURE}, "
                "Filter::Not(&Filter::Subtype(Subtype::Skeleton))]))",
            ),
        ),
        (
            "ember-fist zubera",
            moves("Players::EachPlayer", "died(&Filter::Subtype(Subtype::Zubera))"),
        ),
        (
            "ichor shade",
            moves(
                "Players::EachPlayer",
                "put_into_graveyard(&Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), "
                f"{CREATURE}]), Some(Zone::Battlefield))",
            ),
        ),
        (
            "barrin, tolarian archmage",
            moves("Players::You", "put_into_hand(&Filter::Any)"),
        ),
        (
            "cruel calculations",
            moves(
                "target_player()",
                "put_into_graveyard(&Filter::Not(&Filter::Token), Some(Zone::Library))",
            ),
        ),
        (
            "that's rough buddy",
            "Amount::Tally(Players::You, Tally::CreaturesLeft, Span::ThisTurn)",
        ),
        (
            "garna, the bloodflame",
            f"return_to_hand(cards_in(Zone::Graveyard, &you(), Filter::All(&[{CREATURE}, "
            "Filter::PutIntoGraveyardThisTurn { from: None }])))",
        ),
        (
            "moira, urborg haunt",
            "Filter::PutIntoGraveyardThisTurn { from: Some(Zone::Battlefield) }",
        ),
    ),
)
def test_a_draft(card: str, expression: str) -> None:
    assert refusals(CARDS[card]) == []
    assert expression in drafted(CARDS[card])


@pytest.mark.parametrize(
    ("card", "old", "new"),
    (
        ("caller of the claw", '"ZoneChangeCountThisTurn"', '"NoSuchKind"'),
        ("moira, urborg haunt", '"ZoneChangedThisTurn"', '"NoSuchKind"'),
        # A zone no reader knows, and a player the text does not name.
        ("cult conscript", '"to": "Graveyard"', '"to": "NoSuchZone"'),
        ("garna, the bloodflame", '"to": "Graveyard"', '"to": "NoSuchZone"'),
        ("caller of the claw", "put into your graveyard", "put into their graveyard"),
        ("ember-fist zubera", "Zubera that died", "Zubera that left"),
    ),
)
def test_a_neighbouring_shape_is_refused(card: str, old: str, new: str) -> None:
    assert refusals(changed(card, old, new)) != []
