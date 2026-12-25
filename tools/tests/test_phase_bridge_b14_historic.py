""" "Historic" (CR 700.6) in a cast trigger, a target, a cost, a dig and a static ability, read
from the real Phase JSON of cards that say it (`bridge/b14_historic.py`)."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, compose, shapes, triggers
from vellum_tools.phase_draft.node import Json

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-historic.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def loaded(name: str) -> tuple[Json, Build]:
    entry = copy.deepcopy(CARDS[name])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    return entry, Build(oracle_lines=lines.splitlines())


def trigger(name: str, **changes: object) -> str:
    entry, build = loaded(name)
    raw = cast(list[Json], entry["triggers"])[0]
    return triggers.abilities({**raw, **changes}, build)[0].expression()


def cast_filter(*properties: Json) -> Json:
    return {
        "type": "Typed",
        "type_filters": ["Card"],
        "controller": None,
        "properties": list(properties),
    }


def test_a_historic_spell() -> None:
    assert trigger("jhoira, weatherlight captain") == (
        "Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))"
        ".effect(&draw(you(), 1))"
    )


def test_a_historic_spell_once_each_turn() -> None:
    assert trigger("sarah jane smith").startswith(
        "Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))"
        ".triggers_once_each_turn()"
    )


@pytest.mark.parametrize("name", ["jhoira, weatherlight captain", "sarah jane smith"])
def test_a_cast_that_disagrees_with_the_word_is_refused(name: str) -> None:
    for other in (cast_filter(), cast_filter(cast(Json, {"type": "Multicolored"}))):
        with pytest.raises(Unsupported):
            trigger(name, valid_card=other)


def node(name: str, field: str, index: int = 0) -> tuple[Json, Build]:
    entry, build = loaded(name)
    return cast(list[Json], entry[field])[index], build


def ability(name: str) -> str:
    raw, build = node(name, "abilities")
    return compose.ability(raw, build).expression()


def static(name: str) -> str:
    raw, build = node(name, "static_abilities")
    return phase_draft.statics.static(raw, build).expression()


def test_a_historic_target() -> None:
    assert (
        "TargetSpec::one(TargetKind::GraveyardCard, Filter::All(&["
        "Filter::Whose(&Players::You), Filter::Historic]))"
    ) in ability("samwise gamgee")
    assert (
        "TargetSpec::one(TargetKind::Permanent, Filter::All(&["
        "Filter::Whose(&Players::You), Filter::Historic])).other()"
    ) in trigger("guardians of koilos")


def test_a_historic_card_from_among_them() -> None:
    assert ability("board the weatherlight") == (
        "Ability::spell().effect(&dig(you(), 5, "
        "Taken::Choose(&may_reveal_into_hand(Filter::Historic)), LibraryOrder::Random))"
    )


def test_a_historic_card_to_discard() -> None:
    assert "CostPart::discard(Filter::Historic)" in ability("sanctum spirit")
    raw, build = node("sanctum spirit", "abilities")
    build.oracle_lines = ["Discard a card: ~ gains indestructible until end of turn."]
    with pytest.raises(Unsupported):
        compose.ability(raw, build)


def test_historic_spells_a_static_ability_reads() -> None:
    assert "Filter::Historic, SpellCost::Less(1)" in static("jhoira's familiar")
    assert "Governed::CastSpells(Filter::Historic)" in static(
        "raff capashen, ship's mage"
    )


def test_a_permanent_that_is_not_historic() -> None:
    assert ability("desynchronization") == (
        "Ability::spell().effect(&return_to_hand(permanents(Filter::All(&["
        "Filter::Not(&Filter::Types(Types::LAND)), Filter::Not(&Filter::Historic)]))))"
    )


def test_a_property_nobody_reads_is_refused() -> None:
    raw, build = node("guardians of koilos", "triggers")
    properties = raw["execute"]["effect"]["target"]["properties"]  # type: ignore[index]
    properties[properties.index({"type": "Historic"})] = {"type": "NoSuchKind"}
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(raw, build)
    assert raised.value.node_kind == "target_property:NoSuchKind"
