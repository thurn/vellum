"""Moves of every card from a graveyard, a hand, a library or exile, and reveals of a hand
with more sentences after them, from real Phase JSON."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import draft
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-zoneall.json"


def drafted(name: str) -> draft.Draft:
    entry = cast(dict[str, Json], json.loads(FIXTURE.read_text(encoding="utf-8")))[name]
    types = cast(list[str], cast(Json, entry["card_type"])["core_types"])
    face = {
        "name": entry["name"],
        "oracle_text": entry["oracle_text"],
        "type_line": " ".join(types),
    }
    record: Json = {"name": entry["name"], "layout": "normal", "faces": [face]}
    return draft.compose(record, entry, tuple)


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        (
            "go blank",
            [
                ".effect(&sequence(&[discard(target_player(), 2), "
                "exile(graveyard_of(&target_player()))]))"
            ],
        ),
        (
            "angel of finality",
            [
                ".target(&TargetSpec::player()).effect(&"
                "exile(graveyard_of(&target_player())))"
            ],
        ),
        ("leveler", ["when_enters(&exile(library_of(&Players::You)))"]),
        (
            "arjun, the shifting flame",
            [
                "put_into_library(hand_of(&Players::You), LibraryPosition::Bottom), "
                "Effect::Draw { player: you(), count: Amount::ThatMany }"
            ],
        ),
        (
            "whirlpool drake",
            [
                "shuffle_into(you(), hand_of(&Players::You)), "
                "Effect::Draw { player: you(), count: Amount::ThatMany }"
            ],
        ),
        (
            "saprazzan bailiff",
            [
                "when_enters(&exile(Objects::All { zone: Zone::Graveyard, filter: "
                "Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), "
                "Filter::Types(Types::ENCHANTMENT)]) }))",
                ".effect(&return_to_hand(Objects::All { zone: Zone::Graveyard, ",
            ],
        ),
        (
            "gitaxian probe",
            [
                ".effect(&sequence(&[look_at(you(), hand_of(&target_player())), "
                "draw(you(), 1)]))"
            ],
        ),
        (
            "oblivion ring",
            [
                ".effect(&exile_linked(target()))",
                "Ability::triggered(&Trigger::LEAVES).effect(&"
                "return_to_battlefield(exiled_with_this()))",
            ],
        ),
        (
            "cold storage",
            [".effect(&exile_linked(target()))", "exiled_with_this()"],
        ),
    ],
)
def test_moves_of_every_card(name: str, expected: list[str]) -> None:
    proposal = drafted(name)
    assert proposal.complete, proposal.unresolved
    for part in expected:
        assert part in proposal.expression


def test_the_hand_of_each_player_in_turn_is_rejected() -> None:
    proposal = drafted("teferi's puzzle box")
    assert not proposal.complete
    assert {issue.node_kind for issue in proposal.unresolved} == {
        "effect:ChangeZoneAll.origin"
    }
