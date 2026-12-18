"""The readers for `triggers:TapsForMana` (`bridge/b4_tapped_for_mana.py`), fed Phase's own
JSON for each card."""

import copy
import json
from pathlib import Path

import pytest

from vellum_tools.phase_draft import Build, Unsupported, triggers

FIXTURE: Path = (
    Path(__file__).parent / "fixtures" / "phase-bridge-b4_tapped_for_mana.json"
)
CARDS: dict[str, dict[str, object]] = json.loads(FIXTURE.read_text())


def trigger(card: str, index: int = 0) -> tuple[dict[str, object], Build]:
    """A copy of the card's trigger node and a build with the card's Oracle lines."""
    entry = CARDS[card]
    build = Build()
    build.oracle_lines = str(entry["oracle_text"]).split("\n")
    nodes = entry["triggers"]
    assert isinstance(nodes, list)
    return copy.deepcopy(nodes[index]), build


def test_utopia_sprawl_reads_as_chosen_color_mana_change() -> None:
    node, build = trigger("utopia sprawl")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::mana_change(&ManaChange::Adds "
        "{ tapped: Tapped::AttachedTo, added: Added::ChosenColor })"
    )
    assert drafted.effects == ()


def test_fertile_ground_reads_as_any_color_mana_change() -> None:
    node, build = trigger("fertile ground")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::mana_change(&ManaChange::Adds "
        "{ tapped: Tapped::AttachedTo, added: Added::AnyColor(1) })"
    )
    assert drafted.effects == ()


def test_overgrowth_reads_as_fixed_mana_change() -> None:
    node, build = trigger("overgrowth")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::mana_change(&ManaChange::Adds "
        "{ tapped: Tapped::AttachedTo, added: Added::Of(ManaSet::of(ManaColor::Green, 2)) })"
    )
    assert drafted.effects == ()


def test_market_festival_reads_as_two_any_color_mana_change() -> None:
    node, build = trigger("market festival")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::mana_change(&ManaChange::Adds "
        "{ tapped: Tapped::AttachedTo, added: Added::AnyColor(2) })"
    )
    assert drafted.effects == ()


def test_mana_flare_reads_as_type_produced_mana_change() -> None:
    node, build = trigger("mana flare")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::mana_change(&ManaChange::Adds "
        "{ tapped: Tapped::A(Filter::LAND), added: Added::TypeProduced })"
    )
    assert drafted.effects == ()


def test_manabarbs_reads_as_tapped_for_mana_trigger() -> None:
    node, build = trigger("manabarbs")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::tapped_for_mana("
        "vellum_card::Subject::A(Filter::Types(Types::LAND)), Players::EachPlayer))"
    )
    assert drafted.effects == ("deal_damage_to(that_player(), 1)",)


def test_burning_earth_reads_as_nonbasic_land_tapped_for_mana_trigger() -> None:
    node, build = trigger("burning earth")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.builder == (
        "Ability::triggered(&Trigger::tapped_for_mana("
        "vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::LAND), "
        "Filter::Not(&Filter::Supertypes(Supertypes::BASIC))])), Players::EachPlayer))"
    )
    assert drafted.effects == ("deal_damage_to(that_player(), 1)",)


def test_zhur_taa_druid_damages_each_opponent() -> None:
    node, build = trigger("zhur-taa druid")
    (drafted,) = triggers.abilities(node, build)
    assert drafted.effects == (
        "Effect::DealDamage { to: Recipients::Players(each_opponent()), "
        "amount: Amount::Fixed(1) }",
    )


def test_elvish_guidance_dynamic_count_is_rejected() -> None:
    node, build = trigger("elvish guidance")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "mana.count:Ref"


def test_snowfall_optional_mana_is_rejected() -> None:
    node, build = trigger("snowfall")
    with pytest.raises(Unsupported):
        triggers.abilities(node, build)


def test_gauntlet_of_power_chosen_color_tap_is_rejected() -> None:
    node, build = trigger("gauntlet of power")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:TapsForMana.mana_color_filter"


def test_groundchuck_without_additional_contribution_is_rejected() -> None:
    node, build = trigger("groundchuck & dirtbag")
    with pytest.raises(Unsupported) as raised:
        triggers.abilities(node, build)
    assert raised.value.node_kind == "trigger:TapsForMana.contribution"
