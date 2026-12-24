"""The mana line of a land with basic land types (`bridge/b13_duals.py`)."""

import copy
import json
from pathlib import Path
from typing import Any

from vellum_tools import draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-duals.json"
CARDS: dict[str, Any] = json.loads(FIXTURE.read_text())


def proposal(name: str, oracle: str | None = None, phase: Any = None) -> draft.Draft:
    record = copy.deepcopy(CARDS[name]["record"])
    entry = copy.deepcopy(phase if phase is not None else CARDS[name]["phase"])
    if oracle is not None:
        record["faces"][0]["oracle_text"] = oracle
        entry["oracle_text"] = oracle
    return draft.compose(record, entry, tuple)


def mana(color: str) -> str:
    return f"    Ability::tap_for_mana(ManaSet::one(ManaColor::{color})),\n"


def test_a_dual_land_writes_the_ability_of_each_type() -> None:
    drafted = proposal("Alpine Meadow")
    assert drafted.complete
    assert drafted.expression == (
        "Printed::AlpineMeadow.abilities(&[\n"
        + mana("White")
        + mana("Red")
        + "    Ability::replacing(&Replacement::ENTERS_TAPPED),\n]).card()"
    )


def test_a_triome_writes_three_abilities() -> None:
    drafted = proposal("Raugrin Triome")
    assert drafted.complete
    for color in ("White", "Blue", "Red"):
        assert mana(color) in drafted.expression


def test_a_line_with_another_color_is_refused() -> None:
    oracle = CARDS["Alpine Meadow"]["record"]["faces"][0]["oracle_text"]
    drafted = proposal("Alpine Meadow", oracle.replace("{W}", "{G}"))
    assert not drafted.complete


def test_an_ability_that_disagrees_with_the_types_is_refused() -> None:
    entry = copy.deepcopy(CARDS["Alpine Meadow"]["phase"])
    entry["abilities"][0]["effect"]["produced"]["colors"] = ["Green"]
    assert not proposal("Alpine Meadow", phase=entry).complete
