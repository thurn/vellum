"""The readers of replacements that change life gained, entry, death and damage
(`bridge/b16_replacements.py`), fed Phase's own JSON.
"""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import replacement

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b16-replacements.json"
)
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


def test_multiplies_life_gained() -> None:
    assert read("Boon Reflection") == (
        "Ability::replacing(&Replacement::multiplies_life_gained(Players::You, 2))"
    )


def test_adds_to_life_gained() -> None:
    assert read("Heron of Hope") == (
        "Ability::replacing(&Replacement::plus_life_gained(Players::You, 1))"
    )


def test_refuses_an_unknown_change_of_life_gained() -> None:
    found, build = node("Boon Reflection")
    effect = found["execute"]["effect"]  # type: ignore[index]
    effect["amount"]["type"] = "NoSuchKind"
    assert rejection(found, build) == "replacement.execute.effect.amount"


def test_reveals_or_controls() -> None:
    assert read("Temple of the Dragon Queen").startswith(
        "Ability::replacing(&Replacement::enters_tapped_unless_reveal_or_control(&"
    )


def test_exiles_this_instead_of_dying() -> None:
    assert read("Possessed Skaab") == (
        "Ability::replacing(&Replacement::this_dies_to(Zone::Exile))"
    )


def test_redirects_damage_while_untapped() -> None:
    expression = read("Martyrs of Korlis")
    assert expression.startswith(
        "Ability::replacing(&Replacement::redirects_damage_matching(&DamageMatch { "
    )
    assert expression.endswith(
        ".only_if(&Condition::Is(Objects::This, Filter::Not(&Filter::Tapped)))"
    )


def test_enters_with_a_multiple_of_a_count() -> None:
    assert read("Hamlet Vanguard").startswith(
        "Ability::replacing(&Replacement::enters_with_counters("
        "CounterKind::PlusOne, &Amount::Times(2, &Amount::Count("
    )
