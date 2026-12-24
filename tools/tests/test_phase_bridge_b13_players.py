"""The one player an effect names (`bridge/b13_players.py`), fed Phase's own JSON for each
card."""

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

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-players.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def read(card: str, **changes: object) -> list[str]:
    """The abilities drafted from the card's one trigger or spell ability, with `changes` to
    its fields after the drafter's normalization."""
    entry = copy.deepcopy(CARDS[card])
    context = render_diff.Context((str(entry["name"]),))
    lines = render_diff.strip_reminder_text(str(entry["oracle_text"]), context)
    entry = shapes.card(entry, lines.splitlines(), context)
    build = Build(oracle_lines=lines.splitlines())
    if entry.get("triggers"):
        raw = cast(list[Json], entry["triggers"])[0]
        return [a.expression() for a in abilities({**raw, **changes}, build)]
    raw = cast(list[Json], entry["abilities"])[0]
    return [ability({**raw, **changes}, build).expression()]


def rejection(card: str, **changes: object) -> str:
    with pytest.raises(Unsupported) as raised:
        read(card, **changes)
    return raised.value.node_kind


def test_the_caster_is_that_player() -> None:
    assert read("aether sting") == [
        "Ability::triggered(&Trigger::casts(Players::EachOpponent, "
        "Filter::Types(Types::CREATURE))).effect(&deal_damage_to(that_player(), 1))"
    ]


def test_a_cast_beside_a_target_is_refused() -> None:
    text = "Whenever an opponent casts a creature spell, target player and that player."
    assert rejection("aether sting", description=text) == "target:TriggeringPlayer"


def test_the_player_of_a_step_is_that_player() -> None:
    assert read("howling mine") == [
        "Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))"
        ".only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))"
        ".effect(&draw(that_player(), 1))"
    ]


def test_that_player_of_an_unread_step_is_refused() -> None:
    text = (
        "At the beginning of each player's draw step, if ~ is untapped, that player or "
        "target player draws an additional card."
    )
    assert rejection("howling mine", description=text) == "target:ScopedPlayer@Phase"


def test_a_targeted_player_is_named_again() -> None:
    assert read("sign in blood") == [
        "Ability::spell().target(&TargetSpec::player()).effect(&sequence(&["
        "draw(target_player(), 2), lose_life(target_player(), 2)]))"
    ]


def test_a_player_named_again_without_a_target_is_refused() -> None:
    effect = CARDS["sign in blood"]["abilities"]
    link = cast(list[Json], effect)[0]["sub_ability"]
    assert rejection(
        "sign in blood", effect=cast(Json, link)["effect"], sub_ability=None
    ) == ("target:DeclaredPlayer@NotOneTargetedPlayer")


def test_the_player_of_a_life_gain() -> None:
    assert read("heroes' reunion") == [
        "Ability::spell().target(&TargetSpec::player())"
        ".effect(&gain_life(target_player(), 7))"
    ]


def test_a_life_gain_of_a_player_the_text_does_not_target_is_refused() -> None:
    assert rejection("heroes' reunion", description="A player gains 7 life.") == (
        "target:player@Player"
    )


def test_the_defending_player_of_this_creature() -> None:
    assert read("alley grifters") == [
        "Ability::triggered(&Trigger::BECOMES_BLOCKED)"
        ".effect(&discard(defending_player(), 1))"
    ]


def test_the_defending_player_of_another_creature_is_refused() -> None:
    assert rejection("leeching sliver") == ("target:DefendingPlayer@NotThisAttacking")


def test_the_controller_of_the_triggering_object() -> None:
    assert read("dingus egg") == [
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::Dies, "
        "vellum_card::Subject::A(Filter::Types(Types::LAND))) })"
        ".effect(&deal_damage_to(controller_of(that_card()), 2))"
    ]


def test_damage_the_object_deals_to_its_controller_is_refused() -> None:
    text = (
        "Whenever a land is put into a graveyard from the battlefield, it deals 2 "
        "damage to that land's controller."
    )
    assert rejection("dingus egg", description=text) == (
        "target:ParentTargetController@NoCertainObject"
    )


def test_the_controller_of_a_targeted_spell() -> None:
    assert read("dismal failure") == [
        "Ability::spell().target(&TargetSpec::spell()).effect(&sequence(&["
        "counter(target()), discard(controller_of(target()), 1)]))"
    ]


def test_computed_damage_to_a_named_player() -> None:
    assert read("creature bond") == [
        "Ability::triggered(&const { Trigger::of(vellum_card::TriggerEvent::Dies, "
        "vellum_card::Subject::AttachedTo) }).effect(&Effect::DealDamage { "
        "to: Recipients::Players(controller_of(that_card())), "
        "amount: Amount::Toughness(Objects::TriggeredOn) })"
    ]
