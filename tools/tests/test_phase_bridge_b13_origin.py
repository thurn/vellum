"""Moves of a card out of a graveyard, and the links that act on the moved card, from real
Phase JSON."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import draft
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-origin.json"

GRAVEYARD = "TargetSpec::one(TargetKind::GraveyardCard, "
YOUR_CREATURE = (
    f"{GRAVEYARD}Filter::All(&[Filter::Types(Types::CREATURE), "
    "Filter::Whose(&Players::You)]))"
)
ANY_CREATURE = f"{GRAVEYARD}Filter::Types(Types::CREATURE))"
UNDER_YOU = (
    "put_onto_battlefield(&PutOnto { objects: target(), under: Some(you()), "
    "tapped: false, linked: false, attacking: None, counters: &[], changed: &[], "
    "attacking_if: None, counters_if: None })"
)
HASTE = (
    "modify(those(), &[Modification::AddKeywords(Keywords::HASTE)], "
    "Duration::Indefinite)"
)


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
            "false defeat",
            [f".target(&{YOUR_CREATURE}).effect(&return_to_battlefield(target()))"],
        ),
        (
            "thraben heretic",
            [f".target(&{ANY_CREATURE}).effect(&exile(target()))"],
        ),
        (
            "argivian find",
            [".effect(&return_to_hand(target()))"],
        ),
        (
            "debtors' knell",
            [f".target(&{ANY_CREATURE}).effect(&{UNDER_YOU})"],
        ),
        (
            "fated return",
            [
                f".effect(&sequence(&[{UNDER_YOU}, modify(those(), "
                "&[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)], "
                "Duration::Indefinite), if_then(Condition::TurnOf(Players::You), "
                "&scry(you(), 2))]))"
            ],
        ),
        (
            "apprentice necromancer",
            [
                f".effect(&sequence(&[return_to_battlefield(target()), {HASTE}, "
                "delay_with(1, those())]))",
                "Ability::triggered(&Trigger::step(TurnStep::End, "
                "Players::EachPlayer).next()).effect(&sacrifice("
                "carried_objects_you_control()))",
            ],
        ),
        (
            "squee, goblin nabob",
            [".in_graveyard().effect(&may(you(), &return_to_hand(this())))"],
        ),
        (
            "abnormal endurance",
            [
                "Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield("
                "&PutOnto { objects: Objects::TriggeredOnIn(Zone::Graveyard), "
                "under: None, tapped: true, linked: false, attacking: None, "
                "counters: &[], changed: &[], attacking_if: None, counters_if: None }))"
            ],
        ),
    ],
)
def test_moves_out_of_a_graveyard(name: str, expected: list[str]) -> None:
    proposal = drafted(name)
    assert proposal.complete, proposal.unresolved
    for part in expected:
        assert part in proposal.expression


def test_a_returned_permanent_that_gains_a_type_is_rejected() -> None:
    proposal = drafted("rise from the grave")
    assert not proposal.complete
    fields = {issue.node_kind.partition("@")[0] for issue in proposal.unresolved}
    assert fields == {"effect:ChangeZone.enters_under"}
