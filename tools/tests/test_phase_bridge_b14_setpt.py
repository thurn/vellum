"""The readers of a base power and toughness (`bridge/b14_setpt.py`), fed Phase's own JSON
for each card."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import phase_draft, render_diff
from vellum_tools.phase_draft import Build, Unsupported, compose, shapes

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b14-setpt.json"
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def shaped(card: str) -> tuple[dict[str, object], Build]:
    raw = copy.deepcopy(CARDS[card])
    lines = str(raw["oracle_text"]).split("\n")
    build = Build(oracle_lines=lines, card_type=raw["card_type"])
    return shapes.card(raw, lines, render_diff.Context(())), build


def node(entry: dict[str, object], field: str) -> dict[str, object]:
    return cast(list[dict[str, object]], entry[field])[0]


def effects(card: str, *, x_spell: bool = False) -> str:
    entry, build = shaped(card)
    build.has_x = build.is_spell = x_spell
    return ", ".join(compose.ability(node(entry, "abilities"), build).effects)


def test_base_power_and_toughness_x() -> None:
    assert effects("biomass mutation", x_spell=True) == (
        "modify(permanents(Filter::All(&[Filter::Types(Types::CREATURE), "
        "Filter::Whose(&Players::You)])), &[Modification::SetBasePt(&Amount::X, "
        "&Amount::X)], Duration::EndOfTurn)"
    )


def test_base_power_alone() -> None:
    assert "&[Modification::SetBasePower(&Amount::Fixed(0))]" in effects(
        "island of wak-wak"
    )


def test_a_pair_phase_writes_twice_is_one_modification() -> None:
    drafted = effects("turn to frog")
    assert (
        drafted.count("Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1))")
        == 1
    )


def test_the_x_of_an_activated_ability_and_every_creature_type() -> None:
    assert (
        "&[Modification::SetBasePt(&Amount::X, &Amount::X), "
        "Modification::AddEveryCreatureType]"
    ) in effects("mirror entity")


def test_its_mana_value_of_the_target() -> None:
    assert (
        "Modification::SetBasePt(&Amount::ManaValue(target()), "
        "&Amount::ManaValue(target()))"
    ) in effects("sydri, galvanic genius")


def test_its_mana_value_of_each_permanent_a_static_ability_affects() -> None:
    entry, build = shaped("march of the machines")
    drafted = phase_draft.statics.static(node(entry, "static_abilities"), build)
    assert (
        "Modification::SetBasePt(&Amount::ManaValue(Objects::Those), "
        "&Amount::ManaValue(Objects::Those))"
    ) in drafted.expression()


def test_discard_any_number_of_cards() -> None:
    assert "discard_up_to(you(), 255)" in effects("into the night")


def test_one_side_of_a_printed_pair_is_refused() -> None:
    entry, build = shaped("biomass mutation")
    build.has_x = build.is_spell = True
    ability = node(entry, "abilities")
    effect = cast(dict[str, list[dict[str, list[object]]]], ability["effect"])
    effect["static_abilities"][0]["modifications"].pop()
    with pytest.raises(Unsupported) as refused:
        compose.ability(ability, build)
    assert refused.value.node_kind == "modification:SetPowerDynamic.sides"


def test_its_mana_value_of_several_permanents_is_refused() -> None:
    entry, build = shaped("sydri, galvanic genius")
    ability = node(entry, "abilities")
    effect = cast(dict[str, list[dict[str, object]]], ability["effect"])
    effect["static_abilities"][0]["affected"] = {"type": "NoSuchKind"}
    with pytest.raises(Unsupported) as refused:
        compose.ability(ability, build)
    assert refused.value.node_kind == "modification:SetPowerDynamic@Recipient"
