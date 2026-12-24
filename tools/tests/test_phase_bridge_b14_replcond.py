"""The readers of when and for whom a replacement effect applies
(`bridge/b14_replcond.py`), fed Phase's own JSON.
"""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import replacement

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-replcond.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def node(card: str) -> tuple[dict[str, object], Build]:
    """The card's first replacement as the drafter hands it over, and the face."""
    context = render_diff.context_of(card, [card])
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    replacements = entry["replacements"]
    assert isinstance(replacements, list)
    found = replacements[0]
    assert isinstance(found, dict)
    return found, Build(oracle_lines=lines)


def read(card: str) -> str:
    found, build = node(card)
    return replacement(found, build).expression()


def rejection(found: dict[str, object], build: Build) -> str:
    with pytest.raises(Unsupported) as raised:
        replacement(found, build)
    return raised.value.node_kind


def test_two_basic_lands() -> None:
    assert read("Canopy Vista") == (
        "Ability::replacing(&Replacement::enters_tapped_unless_you_control("
        "2, &Filter::All(&[Filter::Types(Types::LAND), "
        "Filter::Supertypes(Supertypes::BASIC)])))"
    )


def test_tapped_if_you_control_other_lands() -> None:
    expression = read("Cave of the Frost Dragon")
    assert expression.startswith(
        "Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare("
    )
    assert "Objects::Other(" in expression


def test_an_opponents_creature_is_exiled_instead() -> None:
    expression = read("Stone of Erech")
    assert expression.startswith("Ability::replacing(&Replacement::put_into(")
    assert expression.endswith(
        "Filter::InZone(Zone::Battlefield)]), Zone::Graveyard, Zone::Exile))"
    )


def test_two_groups_enter_tapped() -> None:
    assert read("Thalia, Heretic Cathar").startswith(
        "Ability::replacing(&Replacement::enter_tapped(&Filter::AnyOf(&["
    )


@pytest.mark.parametrize("card", ["Canopy Vista", "Stone of Erech"])
def test_an_unknown_instruction_is_refused(card: str) -> None:
    found, build = node(card)
    execute = found["execute"]
    assert isinstance(execute, dict)
    execute["effect"] = {"type": "NoSuchKind"}
    assert rejection(found, build) != ""
