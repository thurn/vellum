"""The wordings of damage triggers (`bridge/b13_damage.py`), fed Phase's own JSON for each
card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-damage.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def granted(entry: Json) -> Json:
    """The trigger inside the quotation of the card's first static ability."""
    static, *_ = cast(list[Json], entry["static_abilities"])
    return next(
        cast(Json, change["trigger"])
        for change in cast(list[Json], static["modifications"])
        if change["type"] == "GrantTrigger"
    )


def read(card: str, **changes: object) -> tuple[str, Build]:
    """The ability drafted from the card's first trigger, printed or granted."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    triggers = cast(list[Json], entry.get("triggers") or [])
    raw = triggers[0] if triggers else granted(entry)
    build = Build(oracle_lines=lines.splitlines())
    (drafted,) = abilities({**raw, **changes}, build)
    return drafted.expression(), build


def rejection(card: str, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, **changes)
    return raised.value.node_kind


def test_a_trigger_in_quotations() -> None:
    assert read("sixth sense")[0] == (
        "Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)"
        ".effect(&may(you(), &draw(you(), 1)))"
    )
    assert read("mephidross vampire")[0] == (
        "Ability::triggered(&Trigger::deals_damage(Subject::This, Dealing::Any, "
        "DealtTo::Permanent(&creature())))"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )


def test_a_player_or_planeswalker() -> None:
    assert read("dreadhorde butcher")[0] == (
        "Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER)"
        ".effect(&add_counters(this(), CounterKind::PlusOne, 1))"
    )


def test_a_player_or_battle_is_refused() -> None:
    assert rejection("beamtown beatstick") == "DamageDone.valid_target:Or.Battle"


def test_defending_player_is_refused() -> None:
    assert rejection("electryte") == "DamageDone.wording"


def test_one_or_more_creatures_deal_combat_damage() -> None:
    drafted, build = read("professional face-breaker")
    assert drafted == (
        "Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1))"
    )
    assert build.statics == [
        "const TRIGGER_0: Trigger = Trigger::combat_damage_batch("
        "Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]), "
        "Players::EachPlayer);"
    ]


def test_a_batch_of_any_damage_is_refused() -> None:
    assert rejection("the thing, ben grimm") == (
        "trigger:DamageDoneOnceByController.damage_kind"
    )
