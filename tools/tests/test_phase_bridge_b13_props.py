"""The `Named`, `ColorCount`, `Counters` and `WasDealtDamageThisTurn` filter properties
(`bridge/b13_props.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.compose import ability
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-props.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, edit: tuple[str, str] = ("", "")) -> list[str]:
    """The abilities of the card's first trigger or spell ability, with `edit`'s first
    piece of the Phase JSON replaced by its second."""
    text = json.dumps(CARDS[card])
    assert edit[0] in text
    if edit[0]:
        text = text.replace(edit[0], edit[1])
    entry = cast(Json, json.loads(text))
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(copy.deepcopy(entry), lines.splitlines(), context)
    build = Build(oracle_lines=lines.splitlines())
    if entry.get("triggers"):
        raw = cast(list[Json], entry["triggers"])[0]
        return [a.expression() for a in abilities(raw, build)]
    raw = cast(list[Json], entry["abilities"])[0]
    return [ability(raw, build).expression()]


def rejection(card: str, edit: tuple[str, str]) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, edit)
    return raised.value.node_kind


def test_a_lowercase_name_is_written_as_the_card_store_prints_it() -> None:
    assert read("squadron hawk") == [
        "when_enters(&may(you(), &Effect::Search { player: Players::You, "
        'filter: Filter::Named("Squadron Hawk"), count: Amount::Fixed(3), '
        "found: Found::RevealToHand }))"
    ]


def test_a_name_that_is_no_card_is_refused() -> None:
    edit = ('"name": "squadron hawk"}', '"name": "squadron hawk in your hand"}')
    assert rejection("squadron hawk", edit) == "target_property:Named"


def test_no_color_is_colorless() -> None:
    assert read("ancient stirrings") == [
        "Ability::spell().effect(&dig(you(), 5, Taken::Choose("
        "&may_reveal_into_hand(Filter::Colorless)), LibraryOrder::Any))"
    ]


def test_exactly_one_color_is_refused() -> None:
    assert (
        rejection("ultimate price", ("", ""))
        == "target_property:ColorCount@monocolored"
    )


def test_no_counter_is_a_negation() -> None:
    assert read("damning verdict") == [
        "Ability::spell().effect(&destroy(permanents(Filter::All(&["
        "Filter::Types(Types::CREATURE), Filter::Not(&with_any_counter())]))))"
    ]


def test_a_number_of_counters_is_refused() -> None:
    edit = ('{"type": "Fixed", "value": 0}', '{"type": "Fixed", "value": 2}')
    assert rejection("damning verdict", edit) == "target_property:Counters@count"


def test_a_creature_dealt_damage_this_turn() -> None:
    assert read("final-sting faerie") == [
        "Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::one("
        "TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::DealtDamageThisTurn]))).effect(&destroy(target()))"
    ]
