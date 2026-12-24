"""The reader of Phase's `AddTargetReplacement` (`bridge/b13_exileinstead.py`), fed Phase's
own JSON."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b13-exileinstead.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def read(card: str) -> tuple[str, ...]:
    """The effects of the card's one spell ability, as the drafter hands it over."""
    context = render_diff.context_of(card, [card], True)
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    abilities = entry["abilities"]
    assert isinstance(abilities, list)
    node = abilities[0]
    assert isinstance(node, dict)
    build = Build(oracle_lines=lines, is_spell=True)
    return ability(node, build).effects


def test_magma_spray_exiles_its_target_if_it_would_die() -> None:
    assert read("Magma Spray") == (
        "Effect::DealDamage { to: Recipients::Permanents(target()), "
        "amount: Amount::Fixed(2) }",
        "exile_instead_if_dies_this_turn(target())",
    )


def test_a_rider_about_every_creature_dealt_damage_is_rejected() -> None:
    with pytest.raises(Unsupported) as raised:
        read("Anger of the Gods")
    assert raised.value.node_kind == "effect:AddTargetReplacement.wording"
