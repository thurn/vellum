"""Delayed triggered abilities about an earlier object, read from real Phase JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-delayed.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    spell = any(a.get("kind") == "Spell" for a in cast(list[Json], entry["abilities"]))
    context = render_diff.context_of(name, [name], spell)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set())


def reasons(drafted: draft.PhaseCandidates) -> list[str]:
    return [clause.node_kind or clause.reason for clause in drafted.rejected]


NEXT_END = "Trigger::step(TurnStep::End, Players::EachPlayer).next()"
DIES = (
    "Trigger::of(vellum_card::TriggerEvent::Dies, "
    "vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)))"
    ".until(Duration::EndOfTurn)"
)


@pytest.mark.parametrize(
    ("card", "makes", "trigger", "effect"),
    (
        (
            "roon of the hidden realm",
            "delay_with($DELAYED0, those())",
            NEXT_END,
            "return_to_battlefield(carried_object())",
        ),
        (
            "mogg cannon",
            "delay_with($DELAYED0, target())",
            NEXT_END,
            "destroy(carried_object())",
        ),
        (
            "a good day to die",
            "delay_with($DELAYED0, target())",
            DIES,
            "draw(you(), 1)",
        ),
        (
            "searing blood",
            "delay_with($DELAYED0, target())",
            DIES,
            "deal_damage_to(controller_of(Objects::TriggeredOn), 3)",
        ),
        (
            "death frenzy",
            "grant_trigger($DELAYED0)",
            "Trigger::of(vellum_card::TriggerEvent::Dies, "
            "vellum_card::Subject::A(Filter::Types(Types::CREATURE)))"
            ".until(Duration::EndOfTurn)",
            "gain_life(you(), 1)",
        ),
    ),
)
def test_delayed_ability(card: str, makes: str, trigger: str, effect: str) -> None:
    drafted = candidates(CARDS[card])
    assert reasons(drafted) == []
    assert drafted.abilities[0].ability.effects[-1] == makes
    assert drafted.build.delayed == [
        f"Ability::triggered(&{trigger}).effect(&{effect})"
    ]


def test_an_object_no_link_names_is_refused() -> None:
    entry = copy.deepcopy(CARDS["roon of the hidden realm"])
    exile = cast(list[Json], entry["abilities"])[0]
    cast(Json, exile["effect"])["destination"] = "Hand"
    assert "CreateDelayedTrigger.effect@carried" in reasons(candidates(entry))


def test_the_upkeep_of_the_hosts_controller_is_refused() -> None:
    assert reasons(candidates(CARDS["soul bleed"])) == [
        "trigger:Phase.enchanted-controller"
    ]
