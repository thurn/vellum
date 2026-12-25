"""Tokens that are attached, sized or printed with a name, and attaching to them."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import compose, triggers
from vellum_tools.phase_draft.build import Ability, Build
from vellum_tools.phase_draft.node import Json, Unsupported

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-tokens.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text())


def node(name: str, field: str, index: int = 0) -> Json:
    return cast(list[Json], CARDS[name][field])[index]


def made(name: str) -> Build:
    records = cast(list[Json], CARDS[name].get("records", []))
    return Build(made_tokens=lambda: records)


def triggered(name: str, index: int = 0) -> tuple[list[Ability], Build]:
    build = made(name)
    return [triggers.triggered(node(name, "triggers", index), build)], build


def expression(name: str) -> tuple[str, Build]:
    abilities, build = triggered(name)
    return abilities[0].expression(), build


def test_attach_to_the_token_just_created() -> None:
    result, _ = expression("Ancestral Blade")
    assert result == (
        "when_enters(&sequence(&[create_tokens(you(), &SOLDIER, 1), "
        "attach(this(), those())]))"
    )


def test_attach_to_the_creature_that_triggered() -> None:
    result, _ = expression("Ronin Warclub")
    assert result.endswith(".effect(&attach(this(), that_card()))")


def test_attaching_an_object_of_an_unknown_kind_is_refused() -> None:
    raw = node("Auriok Windwalker", "abilities")
    effect = cast(dict[str, object], raw["effect"])
    raw = {**raw, "effect": {**effect, "attachment": {"type": "NoSuchKind"}}}
    with pytest.raises(Unsupported) as error:
        compose.ability(raw, Build())
    assert error.value.node_kind == "target:NoSuchKind"


def test_a_role_is_created_attached_to_the_target() -> None:
    build = made("Monstrous Rage")
    ability = compose.ability(node("Monstrous Rage", "abilities"), build)
    assert (
        "Effect::Keyword(&create_role(&MONSTER_ROLE, target()))" in ability.expression()
    )
    assert build.creating == ["&MONSTER_ROLE"]


def test_a_role_without_a_shared_static_is_refused() -> None:
    text = json.dumps(node("Charmed Clothier", "triggers"))
    invented = json.loads(text.replace('"Royal Role"', '"NoSuchKind Role"'))
    with pytest.raises(Unsupported) as error:
        triggers.triggered(invented, made("Charmed Clothier"))
    assert error.value.node_kind == "effect:Token.name"


def test_an_x_x_token_is_created_with_its_size() -> None:
    build = made("Abzan Monument")
    ability = compose.ability(node("Abzan Monument", "abilities"), build)
    assert ability.expression().endswith(
        ".effect(&Effect::CreateSizedTokens(&SIZED_SPIRIT))"
    )
    assert build.statics == [
        "static SPIRIT: CardDef = "
        "Token::SpiritToken.abilities(&[Ability::sized_by_x()]).card();",
        "static SIZED_SPIRIT: SizedTokens = SizedTokens { player: you(), "
        "token: &SPIRIT, count: Amount::Fixed(1), size: Amount::Greatest("
        "Stat::Toughness, &permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)]))) };",
    ]


def test_a_power_and_toughness_from_two_things_is_refused() -> None:
    with pytest.raises(Unsupported) as error:
        triggered("Gemini Engine")
    assert error.value.node_kind == "effect:Token.power"


def test_a_named_land_token_is_matched_to_its_record() -> None:
    name = "David and Carol Marcus, Creators"
    result, build = expression(name)
    assert result == "when_enters(&create_tapped_tokens(you(), &NEW_PLANET, 1))"
    assert build.statics == [
        "static NEW_PLANET: CardDef = Token::NewPlanet.abilities("
        "&[Ability::tap_for_mana(ManaSet::any_color(1))]).card();"
    ]
