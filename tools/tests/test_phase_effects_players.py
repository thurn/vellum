"""Pinned Phase entries for the player, damage, counter, mana and control effects."""

from __future__ import annotations

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools.phase_draft import Build, Json, Node, Unsupported
from vellum_tools.phase_draft.effects import effect

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-effects-players.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))
CREATURES = "Filter::Types(Types::CREATURE)"


def read(name: str, index: int = 0) -> tuple[str, Build]:
    card = CARDS[name]
    raw = cast(list[Json], card["abilities"])[index:][:1]
    raw = (
        raw[0] if raw else cast(Json, cast(list[Json], card["triggers"])[0]["execute"])
    )
    build = Build()
    build.description = str(raw.get("description") or "")
    result = effect(Node(raw["effect"], "effect"), build, raw.get("duration"))
    return result, build


def rejected(name: str, index: int = 0) -> str:
    with pytest.raises(Unsupported) as error:
        read(name, index)
    return str(error.value)


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        ("damnation", f"destroy_without_regeneration(permanents({CREATURES}))"),
        (
            "citywide bust",
            f"destroy(permanents(Filter::All(&[{CREATURES}, toughness_at_least(4)])))",
        ),
        (
            "consume the meek",
            "destroy_without_regeneration(permanents(Filter::All(&["
            f"{CREATURES}, mana_value_at_most(3)])))",
        ),
        (
            "blasphemous act",
            "Effect::DealDamage { to: Recipients::Permanents("
            f"permanents({CREATURES})), amount: Amount::Fixed(13) }}",
        ),
        (
            "delayed blast fireball",
            "Effect::DealDamage { to: Recipients::Both(each_opponent(), permanents("
            f"Filter::All(&[{CREATURES}, Filter::Whose(&Players::EachOpponent)]))), "
            "amount: Amount::Fixed(5) }",
        ),
        (
            "flame rift",
            "Effect::DealDamage { to: Recipients::Players(each_player()), "
            "amount: Amount::Fixed(4) }",
        ),
        (
            "akroan phalanx",
            "modify(permanents(Filter::All(&["
            f"{CREATURES}, Filter::Whose(&Players::You)])), "
            "&[Modification::ModifyPt(1, 0)], Duration::EndOfTurn)",
        ),
    ],
)
def test_effects_on_every_permanent_or_player(name: str, expected: str) -> None:
    result, build = read(name)
    assert result == expected
    assert build.targets == []


def test_damage_to_each_creature_that_is_not_a_subtype() -> None:
    assert read("breath weapon")[0] == (
        "Effect::DealDamage { to: Recipients::Permanents(permanents(Filter::All(&["
        f"{CREATURES}, Filter::Not(&Filter::Subtype(Subtype::Dragon))]))), "
        "amount: Amount::Fixed(2) }"
    )


def test_gain_control_is_the_controllers_for_the_duration() -> None:
    result, build = read("act of aggression")
    assert result == "modify(target(), &[Modification::Control], Duration::EndOfTurn)"
    assert len(build.targets) == 1


def test_gain_control_without_a_duration_the_text_names_is_rejected() -> None:
    raw = cast(list[Json], CARDS["act of aggression"]["abilities"])[0]
    build = Build()
    build.description = "Gain control of target creature until end of turn."
    with pytest.raises(Unsupported, match="duration"):
        effect(Node(raw["effect"], "effect"), build, None)


def test_every_kind_of_counter() -> None:
    assert read("contagion")[0] == (
        "add_counters(target(), CounterKind::MinusTwoMinusOne, 2)"
    )
    assert read("boon of safety")[0] == (
        "add_counters(target(), CounterKind::Shield, 1)"
    )


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        (
            "nylea's disciple",
            "Effect::GainLife { player: you(), amount: "
            "Amount::Devotion { players: Players::You, colors: Colors::GREEN } }",
        ),
        (
            "lifestream's blessing",
            "Effect::Draw { player: you(), count: Amount::Greatest(Stat::Power, "
            f"&permanents(Filter::All(&[{CREATURES}, Filter::Whose(&Players::You)])))"
            " }",
        ),
    ],
)
def test_variable_amounts(name: str, expected: str) -> None:
    assert read(name)[0] == expected


def test_variable_life_loss_of_a_target_player_adds_its_target() -> None:
    result, build = read("essence harvest")
    assert result.startswith("Effect::LoseLife { player: target_player(), amount: ")
    assert build.targets == ["TargetSpec::player()"]


@pytest.mark.parametrize(
    ("name", "index", "expected"),
    [
        (
            "dark ritual",
            0,
            "add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(3))",
        ),
        (
            "abstergo entertainment",
            0,
            "add_mana_of_kind(you(), ManaColor::Colorless, Amount::Fixed(1))",
        ),
        (
            "abandoned outpost",
            1,
            "add_mana_of_one_color(you(), Amount::Fixed(1))",
        ),
    ],
)
def test_mana_effects(name: str, index: int, expected: str) -> None:
    assert read(name, index)[0] == expected


@pytest.mark.parametrize(
    ("name", "index", "kind"),
    [
        ("channel the suns", 0, "effect:Mana.produced.colors"),
        ("drill too deep", 0, "target.type_filters"),
    ],
)
def test_neighbouring_shapes_are_rejected(name: str, index: int, kind: str) -> None:
    assert kind in rejected(name, index)


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        (
            "abandoned air temple",
            f"add_counters(permanents(Filter::All(&[{CREATURES}, "
            "Filter::Whose(&Players::You)])), CounterKind::PlusOne, 1)",
        ),
        ("apocalypse", "exile(permanents(Filter::Any))"),
        (
            "calamity's wake",
            "exile(Objects::All { zone: Zone::Graveyard, filter: Filter::Any })",
        ),
        (
            "aligned hedron network",
            f"exile_until_this_leaves(permanents(Filter::All(&[{CREATURES}, "
            "power_at_least(5)])))",
        ),
    ],
)
def test_counters_on_and_moves_of_each_permanent(name: str, expected: str) -> None:
    result, build = read(name)
    assert result == expected
    assert build.targets == []


def test_counters_on_each_other_creature_exclude_the_source() -> None:
    result, build = read("arcbound shikari")
    assert result == (
        "add_counters(Objects::Other(&permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), "
        "Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))), "
        "CounterKind::PlusOne, 1)"
    )
    assert build.targets == []


@pytest.mark.parametrize(
    ("name", "kind"),
    [
        ("bottled cloister", "effect:ChangeZoneAll.origin"),
        ("emrakul, the aeons torn", "effect:ChangeZoneAll.target@Any"),
    ],
)
def test_moves_of_other_zones_are_rejected(name: str, kind: str) -> None:
    assert kind in rejected(name)


@pytest.mark.parametrize(
    ("name", "index", "expected", "targets"),
    [
        (
            "abuna acolyte",
            0,
            "prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)",
            1,
        ),
        (
            "kei takahashi",
            0,
            "prevent_next_damage(Recipients::Permanents(target()), 2)",
            1,
        ),
        ("conservator", 0, "prevent_next_damage(Recipients::Players(you()), 2)", 0),
        (
            "samite alchemist",
            0,
            "prevent_next_damage(Recipients::Permanents(target()), 4)",
            1,
        ),
        (
            "decorated griffin",
            0,
            "prevent_damage(Recipients::Players(Players::You), Prevention::Next(1), "
            "None, PreventSide::To, true)",
            0,
        ),
    ],
)
def test_prevent_the_next_damage(
    name: str, index: int, expected: str, targets: int
) -> None:
    result, build = read(name, index)
    assert result == expected
    assert len(build.targets) == targets


@pytest.mark.parametrize(
    ("name", "index", "kind"),
    [
        ("abuna acolyte", 1, "target"),  # "target artifact creature"
        ("collector protector", 0, "target"),  # "you or this creature"
        ("cephalid illusionist", 0, "description"),  # both to and by a target
    ],
)
def test_prevent_damage_rejects_every_other_shape(
    name: str, index: int, kind: str
) -> None:
    assert f"effect:PreventDamage@{kind}" in rejected(name, index)


def test_proliferate_has_no_fields() -> None:
    ability = cast(list[Json], CARDS["atomize"]["abilities"])[0]
    raw = cast(Json, ability["sub_ability"])["effect"]
    assert effect(Node(raw, "effect"), Build(), None) == "Effect::Proliferate"


def test_proliferate_with_an_extra_field_is_rejected() -> None:
    with pytest.raises(Unsupported):
        effect(Node({"type": "Proliferate", "target": None}, "effect"), Build(), None)


@pytest.mark.parametrize(
    ("name", "expected"),
    [
        (
            "aggravated assault",
            f"Effect::Untap(permanents(Filter::All(&[{CREATURES}, Filter::Whose(&Players::You)])))",
        ),
        (
            "dramatic reversal",
            "Effect::Untap(permanents(Filter::All(&[Filter::Not(&Filter::Types(Types::LAND)), "
            "Filter::Whose(&Players::You)])))",
        ),
    ],
)
def test_untap_all_untaps_every_permanent_the_filter_matches(
    name: str, expected: str
) -> None:
    result, build = read(name)
    assert result == expected
    assert build.targets == []


def test_untap_all_with_no_type_is_rejected() -> None:
    raw = {
        "type": "UntapAll",
        "target": {
            "type": "Typed",
            "type_filters": [],
            "controller": "You",
            "properties": [],
        },
    }
    with pytest.raises(Unsupported):
        effect(Node(raw, "effect"), Build(), None)
