"""A head whose links all name its one target (`bridge/b14_targetonly.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes, triggers
from vellum_tools.phase_draft.build import Ability
from vellum_tools.phase_draft.compose import ability

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-targetonly.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(card: str, field: str = "abilities", **changed: object) -> Ability:
    """The card's first ability or trigger of `field`, as the drafter hands it over, with
    the fields of `changed` replaced on that node."""
    context = render_diff.context_of(card, [card], True)
    lines = render_diff.strip_reminder_text(
        str(CARDS[card]["oracle_text"]), context
    ).splitlines()
    entry = shapes.card(copy.deepcopy(CARDS[card]), lines, context)
    nodes = cast(list[object], entry[field])
    node = cast(dict[str, object], nodes[0])
    node.update(changed)
    build = Build(oracle_lines=lines, is_spell=field == "abilities")
    if field == "abilities":
        return ability(node, build)
    (drafted,) = triggers.abilities(node, build)
    return drafted


def rejection(card: str, field: str = "abilities", **changed: object) -> str:
    with pytest.raises(Unsupported) as raised:
        draft(card, field, **changed)
    return raised.value.node_kind


def test_a_search_for_cards_with_the_targets_name() -> None:
    drafted = draft("Pack Hunt", description=CARDS["Pack Hunt"]["oracle_text"])
    assert drafted.targets == ("TargetSpec::creature()",)
    assert drafted.effects == (
        "Effect::Search { player: Players::You, filter: Filter::SameNameAs(&target()), "
        "count: Amount::Fixed(3), found: Found::RevealToHand }",
    )


def test_a_target_that_the_next_instruction_destroys() -> None:
    assert draft("Ramses Overdark").effects == ("destroy(target())",)


def test_two_heads_are_refused() -> None:
    assert rejection("Duel for Dominance") == "effect:TargetOnly"
