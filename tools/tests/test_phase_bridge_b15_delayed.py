"""Delayed abilities about an object the ability used (`bridge/b15_delayed.py`),
fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-delayed.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def draft(
    card: str, field: str, index: int = 0, raw: dict[str, object] | None = None
) -> tuple[str, list[str]]:
    """One ability of `field`, and the delayed or following abilities it lists."""
    raw = copy.deepcopy(raw or CARDS[card])
    name = str(raw["name"])
    lines = str(raw["oracle_text"]).split("\n")
    context = render_diff.context_of(name, [name], False)
    entry = shapes.card(raw, lines, context)
    nodes = cast(list[object], entry[field])
    build = Build(oracle_lines=lines, card_type=entry["card_type"])
    if field == "triggers":
        (drafted,) = phase_draft.triggers.abilities(nodes[index], build)
    else:
        drafted = phase_draft.compose.ability(nodes[index], build)
    return drafted.expression(), [*build.delayed, *build.following]


AT_END_OF_COMBAT = (
    "Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, "
    "Players::EachPlayer).next())"
)


def test_the_other_creature_of_a_block_is_carried_to_end_of_combat() -> None:
    drafted, delayed = draft("aether membrane", "triggers")
    assert "delay_with($DELAYED0, Objects::TriggeredOn)" in drafted
    assert delayed == [f"{AT_END_OF_COMBAT}.effect(&return_to_hand(carried_object()))"]


def test_the_other_creature_of_an_attached_creature_is_carried() -> None:
    drafted, delayed = draft("venom", "triggers")
    assert "delay_with($DELAYED0, Objects::TriggeredOn)" in drafted
    assert delayed == [f"{AT_END_OF_COMBAT}.effect(&destroy(carried_object()))"]


def test_a_block_that_names_no_other_creature_is_rejected() -> None:
    raw = copy.deepcopy(CARDS["aether membrane"])
    trigger = cast(list[dict[str, object]], raw["triggers"])[0]
    del trigger["valid_target"]
    trigger["description"] = str(trigger["description"]).replace(
        "blocks a creature", "blocks"
    )
    with pytest.raises(Unsupported) as error:
        draft("aether membrane", "triggers", raw=raw)
    assert error.value.node_kind == "CreateDelayedTrigger.effect@carried"


def test_it_after_changes_is_what_control_was_gained_of() -> None:
    drafted, delayed = draft("momo's heist", "abilities")
    assert "delay_with($DELAYED0, target())" in drafted
    assert delayed == [
        "Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)"
        ".next()).effect(&sacrifice(carried_objects_you_control()))"
    ]


def test_it_after_a_permanent_change_to_this_is_this() -> None:
    drafted, _ = draft("chimeric coils", "abilities")
    assert "delay_with($DELAYED0, this())" in drafted


def test_it_before_when_you_do_is_the_card_that_died() -> None:
    drafted, following = draft("undead butler", "triggers", 1)
    assert drafted == (
        "Ability::triggered(&Trigger::DIES).effect(&sequence(&["
        "may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))), "
        "reflexive(Condition::Did, 1)]))"
    )
    assert len(following) == 1


def test_that_creature_after_when_you_do_is_rejected() -> None:
    with pytest.raises(Unsupported) as error:
        draft("anointer of valor", "triggers")
    assert error.value.node_kind == "target:TriggeringSource@LaterTrigger"
