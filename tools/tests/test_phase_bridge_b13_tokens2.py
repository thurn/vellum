"""A token's owner, keywords and mana ability, and instructions about it."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import compose, triggers
from vellum_tools.phase_draft.build import Build
from vellum_tools.phase_draft.node import Json, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-tokens2.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text())


def node(name: str, field: str) -> Json:
    return cast(list[Json], CARDS[name][field])[0]


def made(name: str) -> Build:
    records = cast(list[Json], CARDS[name].get("records", []))
    return Build(made_tokens=lambda: records)


def spell(name: str) -> tuple[str, Build]:
    build = made(name)
    return compose.ability(node(name, "abilities"), build).expression(), build


def trigger(name: str) -> str:
    return triggers.triggered(node(name, "triggers"), made(name)).expression()


def test_its_controller_creates_the_token() -> None:
    result, _ = spell("Afterlife")
    assert result.endswith(
        ".effect(&sequence(&[destroy_without_regeneration(target()), "
        "create_tokens(controller_of(nth_target(0)), &SPIRIT, 1)]))"
    )


def test_a_controller_or_that_player_is_refused() -> None:
    with pytest.raises(Unsupported) as error:
        spell("Acorn Catapult")
    assert error.value.node_kind == "Token.owner:ParentTargetController"


def test_counters_go_on_the_token_just_created() -> None:
    assert trigger("Recon Craft Theta") == (
        "when_enters(&sequence(&[create_tokens(you(), &ALIEN, 1), "
        "add_counters(those(), CounterKind::PlusOne, 1)]))"
    )


def test_a_delayed_ability_sacrifices_the_token() -> None:
    result, build = spell("Balduvian Dead")
    assert "create_tokens(you(), &GRAVEBORN, 1), delay_with($DELAYED0, those())" in (
        result
    )
    assert build.delayed == [
        "Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())"
        ".effect(&sacrifice(carried_objects_you_control()))"
    ]


def test_a_delayed_ability_cannot_return_the_token() -> None:
    ability = copy.deepcopy(node("Balduvian Dead", "abilities"))
    delayed = cast(Json, cast(Json, ability["sub_ability"])["effect"])
    cast(Json, delayed["effect"])["effect"] = {
        "type": "ChangeZone",
        "destination": "Battlefield",
        "target": {"type": "LastCreated"},
    }
    with pytest.raises(Unsupported) as error:
        compose.ability(ability, made("Balduvian Dead"))
    assert error.value.node_kind == "CreateDelayedTrigger.effect@carried"


def test_eldrazi_spawn_keep_the_shared_mana_ability() -> None:
    assert trigger("Kozilek's Predator") == (
        "when_enters(&create_tokens(you(), &ELDRAZI_SPAWN, 2))"
    )


def test_a_token_with_infect() -> None:
    result, build = spell("Carrion Call")
    assert result == (
        "Ability::spell().effect(&create_tokens(you(), &PHYREXIAN_INSECT, 2))"
    )
    assert build.statics == [
        "static PHYREXIAN_INSECT: CardDef = "
        "Token::PhyrexianInsectToken.keywords(Keywords::INFECT).card();"
    ]
