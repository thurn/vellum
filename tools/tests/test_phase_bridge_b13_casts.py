"""Cast triggers of a qualified spell (`bridge/b13_casts.py`), fed Phase's own JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import render_diff
from vellum_tools.phase_draft import Build, Unsupported, shapes
from vellum_tools.phase_draft.node import Json
from vellum_tools.phase_draft.triggers import abilities

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-casts.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, index: int = 0, **changes: object) -> tuple[list[str], Build]:
    """The abilities drafted from one of the card's triggers, with `changes` to the
    trigger's fields after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    raw = cast(list[Json], entry["triggers"])[index]
    build = Build(oracle_lines=lines.splitlines())
    drafted = abilities({**raw, **changes}, build)
    return [ability.expression() for ability in drafted], build


def rejection(card: str, index: int = 0, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, index, **changes)
    return raised.value.node_kind


def trigger(card: str, index: int = 0) -> str:
    return read(card, index)[0][0].split(".effect(")[0].split(".target(")[0]


def test_a_mana_value_limit() -> None:
    assert read("skybeast tracker")[0] == [
        "Ability::triggered(&const { Trigger::casts(Players::You, "
        "mana_value_at_least(5)) }).effect(&create_tokens(you(), &FOOD, 1))"
    ]


def test_a_list_of_types_with_commas() -> None:
    assert trigger("april o'neil, human element") == (
        "Ability::triggered(&const { Trigger::casts(each_player(), "
        "Filter::Types(Types::ARTIFACT.union(Types::INSTANT).union(Types::SORCERY))) })"
    )


def test_a_cast_from_exile() -> None:
    assert trigger("kami of celebration", 1) == (
        "Ability::triggered(&const { Trigger::casts_from(Players::You, Filter::Any, "
        "Zone::Exile) })"
    )


def test_a_cast_from_outside_the_hand() -> None:
    assert trigger("flaming tyrannosaurus") == (
        "Ability::triggered(&const { Trigger::casts_outside_hand(Players::You, "
        "Filter::Any) })"
    )


def test_colors_keep_the_order_the_card_says() -> None:
    assert read("putrefaction")[1].statics == [
        "const TRIGGER_0: Trigger = Trigger::casts(each_player(), const { "
        "Filter::AnyOf(&[Filter::Colors(Colors::GREEN), "
        "Filter::Colors(Colors::WHITE)]) });"
    ]


def test_a_filter_that_disagrees_with_the_words_is_refused() -> None:
    lower = {"type": "Typed", "type_filters": [], "controller": None}
    valid_card = {**lower, "properties": [{"type": "CmcGE", "value": {}}]}
    assert rejection("skybeast tracker", valid_card=valid_card) == (
        "trigger:SpellCast@filter CmcGE"
    )
    assert rejection("skybeast tracker", valid_card=None) == (
        "trigger:SpellCast@disagrees"
    )


def test_a_zone_that_disagrees_with_the_words_is_refused() -> None:
    origin = {"type": "Equals", "data": "NoSuchKind"}
    assert rejection("thalia's geistcaller", spell_cast_origin=origin) == (
        "trigger:SpellCast@zone a spell is cast from"
    )
