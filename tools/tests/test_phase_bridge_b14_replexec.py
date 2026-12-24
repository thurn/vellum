"""The readers of what a replacement effect does instead (`bridge/b14_replexec.py`): "enters
tapped with ... counters", another draw, and prevention by and to an enchanted creature or
"other" creatures, fed Phase's own JSON.
"""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import replacement

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-replexec.json"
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


def read(card: str) -> tuple[str, list[str]]:
    """The first ability, and those that follow it."""
    found, build = node(card)
    return replacement(found, build).expression(), build.following


def rejection(found: dict[str, object], build: Build) -> str:
    with pytest.raises(Unsupported) as raised:
        replacement(found, build)
    return raised.value.node_kind


def test_enters_tapped_with_counters() -> None:
    assert read("Saprazzan Skerry") == (
        "Ability::replacing(&Replacement::ENTERS_TAPPED)",
        [
            "Ability::replacing(&Replacement::enters_with_counters("
            "CounterKind::Depletion, &Amount::Fixed(2))).in_paragraph_before()"
        ],
    )


def test_draws_two_instead() -> None:
    assert read("Thought Reflection") == (
        "Ability::replacing(&Replacement::draws(Players::You))"
        ".effect(&draw(you(), 2))",
        [],
    )


def test_draws_after_the_draw_step() -> None:
    assert read("Teferi's Ageless Insight")[0] == (
        "Ability::replacing(&Replacement::draws_except_first_in_draw_step("
        "Players::You)).effect(&draw(you(), 2))"
    )


def test_draw_with_an_empty_hand() -> None:
    expression = read("Blood Scrivener")[0]
    assert expression.startswith(
        "Ability::replacing(&Replacement::draws(Players::You)).only_if(&"
    )


DEALT_BY = (
    "Ability::replacing(&Replacement { replaces: Replaced::Damage(&DamageMatch { "
    "source: Filter::OneOf(&Objects::AttachedTo), combat: None, ..DamageMatch::ANY }), "
    "rewrite: Rewrite::PreventAll })"
)


def test_prevents_what_the_enchanted_creature_deals() -> None:
    assert read("Muzzle") == (DEALT_BY, [])


def test_prevents_to_and_by_the_enchanted_creature() -> None:
    first, following = read("Gaseous Form")
    assert "to: Some(Recipients::Permanents(Objects::AttachedTo))" in first
    assert "combat: Some(true)" in first
    [second] = following
    assert "source: Filter::OneOf(&Objects::AttachedTo)" in second
    assert second.endswith(".in_paragraph_before()")


def test_prevents_damage_to_other_creatures() -> None:
    first = read("Tajic, Legion's Edge")[0]
    assert "Objects::Other(&permanents(" in first
    assert "combat: Some(false)" in first


@pytest.mark.parametrize("card", ["Saprazzan Skerry", "Thought Reflection"])
def test_an_unknown_instruction_is_refused(card: str) -> None:
    found, build = node(card)
    execute = found["execute"]
    assert isinstance(execute, dict)
    execute["effect"] = {"type": "NoSuchKind"}
    assert rejection(found, build) != ""
