"""Casts of a targeted graveyard card (`bridge/b16_castfrom.py`), "target opponent or
planeswalker" and an exact mana value from counters, fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, triggers
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b16-castfrom.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str, index: int = 0, mode: str = "") -> Ability:
    """One ability or trigger of the card, as the drafter hands it over, its effect's
    `mode` replaced where `mode` is given."""
    context = render_diff.context_of(card, [card], True)
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    node = cast(list[dict[str, dict[str, dict[str, object]]]], entry[field])[index]
    if mode:
        node["execute"]["effect"]["mode"] = mode
    build = Build(oracle_lines=lines, is_spell=field == "abilities")
    if field == "abilities":
        return ability(node, build)
    (drafted,) = triggers.abilities(node, build)
    return drafted


def test_an_opponent_or_a_planeswalker_is_one_target() -> None:
    drafted = draft("Burning Fields", "abilities")
    assert drafted.targets == (
        "TargetSpec::one(TargetKind::PermanentOrOpponent, "
        "Filter::Types(Types::PLANESWALKER))",
    )
    assert drafted.effects == ("deal_damage_to_any_target(5)",)


def test_a_free_cast_of_a_graveyard_card_that_is_exiled_instead() -> None:
    drafted = draft("Torrential Gearhulk", "triggers")
    assert drafted.effects == (
        "may_cast_on(you(), target(), "
        "&const { CastTerms::FREE.exiled_instead() })",
    )


def test_a_permission_of_another_mode_is_refused() -> None:
    with pytest.raises(Unsupported) as refused:
        draft("Goblin Dark-Dwellers", "triggers", mode="NoSuchKind")
    assert refused.value.node_kind == "CastFromZone.mode"


def test_a_mana_value_equal_to_the_counters_on_this() -> None:
    drafted = draft("Ratchet Bomb", "abilities", 1)
    assert (
        "Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::Amount("
        "&Amount::Counters(Objects::This, CounterKind::Charge)))"
    ) in drafted.effects[0]
