"""Amounts taken from an earlier object (`bridge/b13_refs.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

from vellum_tools import draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-refs.json"
CARDS: dict[str, draft.Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def drafted(card: str) -> draft.Draft:
    record = cast(draft.Json, copy.deepcopy(CARDS[card]["record"]))
    entry = cast(draft.Json, copy.deepcopy(CARDS[card]["phase"]))
    return draft.compose(record, entry, lambda: (), audit=False)


def expression(card: str) -> str:
    result = drafted(card)
    assert not result.unresolved, result.unresolved
    return result.expression


def rejection(card: str) -> set[str]:
    return {clause.node_kind for clause in drafted(card).unresolved}


def test_that_spells_mana_value_is_the_countered_spells() -> None:
    assert (
        expression("Access Denied")
        == "Printed::AccessDenied.abilities(&[\n    Ability::spell().where_x().target(&TargetSpec::spell()).effect(&sequence(&[counter(target()), create_tokens_arriving(you(), &THOPTER, Amount::ManaValue(target()), Arrival::NONE)])),\n]).card().creating(&[&THOPTER])"
    )


def test_destroyed_by_your_control_counts_those_you_controlled() -> None:
    assert (
        expression("Kaya's Wrath")
        == "Printed::KayasWrath.abilities(&[\n    Ability::spell().effect(&sequence(&[destroy(permanents(Filter::Types(Types::CREATURE))), Effect::GainLife { player: you(), amount: Amount::ThoseOf(Players::You) }])),\n]).card()"
    )


def test_each_creature_destroyed_this_way_is_that_many() -> None:
    assert (
        expression("Fumigate")
        == "Printed::Fumigate.abilities(&[\n    Ability::spell().effect(&sequence(&[destroy(permanents(Filter::Types(Types::CREATURE))), Effect::GainLife { player: you(), amount: Amount::ThatMany }])),\n]).card()"
    )


def test_cards_of_a_kind_milled_this_way_are_counted_among_them() -> None:
    assert (
        expression("Gorging Vulture")
        == "Printed::GorgingVulture.keywords(Keywords::FLYING).abilities(&[\n    when_enters(&sequence(&[mill(you(), 4), Effect::GainLife { player: you(), amount: Amount::Count(&Objects::Matching(&Objects::Those, Filter::Types(Types::CREATURE))) }])),\n]).card()"
    )


def test_a_tapped_creature_bites_another_target() -> None:
    assert (
        expression("Deadshot")
        == "Printed::Deadshot.abilities(&[\n    Ability::spell().targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()]).effect(&sequence(&[Effect::Tap(target()), damage_from(nth_target(0), &Recipients::Permanents(nth_target(1)), Amount::Power(nth_target(0)))])),\n]).card()"
    )


def test_half_rounded_down_is_half() -> None:
    assert (
        expression("Endless Ranks of the Dead")
        == "Printed::EndlessRanksOfTheDead.abilities(&[\n    Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).where_x().effect(&create_tokens_arriving(you(), &ZOMBIE, Amount::Half { of: &Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Zombie), Filter::Whose(&Players::You)]))), round_up: false }, Arrival::NONE)),\n]).card().creating(&[&ZOMBIE])"
    )


def test_half_your_life_is_your_life_halved() -> None:
    assert (
        expression("Cruel Bargain")
        == "Printed::CruelBargain.abilities(&[\n    Ability::spell().effect(&sequence(&[draw(you(), 4), Effect::LoseLife { player: you(), amount: Amount::Half { of: &Amount::Life(Players::You), round_up: true } }])),\n]).card()"
    )


def test_the_x_paid_for_a_spell_is_x() -> None:
    assert (
        expression("Tyvar's Stand")
        == "Printed::TyvarsStand.abilities(&[\n    Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))).effect(&modify(target(), &[Modification::pt_by(&Amount::X, &Amount::X, PtSigns::Plus), Modification::AddKeywords(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))], Duration::EndOfTurn)),\n]).card()"
    )


def test_a_mana_value_limit_may_be_a_count() -> None:
    assert (
        expression("Dominating Vampire")
        == "Printed::DominatingVampire.abilities(&[\n    Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[Filter::Subtype(Subtype::Vampire), Filter::Whose(&Players::You)])))))]))).effect(&sequence(&[modify(target(), &[Modification::Control], Duration::EndOfTurn), Effect::Untap(target()), modify(target(), &[Modification::AddKeywords(Keywords::HASTE)], Duration::EndOfTurn)])),\n]).card()"
    )


def test_a_sacrifice_takes_a_computed_count() -> None:
    assert (
        expression("Smokestack")
        == "Printed::Smokestack.abilities(&[\n    Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(you(), &add_counters(this(), CounterKind::Soot, 1))),\n    Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(&Effect::SacrificeChosen { player: that_player(), filter: Filter::Any, count: Amount::Counters(Objects::This, CounterKind::Soot), distinct_types: Types::NONE, other: false }),\n]).card()"
    )


def test_bolster_takes_a_computed_count() -> None:
    assert (
        expression("Dragonscale General")
        == "Printed::DragonscaleGeneral.abilities(&[\n    Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).where_x().effect(&Effect::Keyword(&KeywordEffect::Bolster { player: you(), count: Amount::Count(&permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), Filter::Tapped]))) })),\n]).card()"
    )


def test_the_damaged_player_loses_half_their_life() -> None:
    assert (
        expression("Quietus Spike")
        == 'Printed::QuietusSpike.abilities(&[\n    Ability::static_ability(&LayerSpec { affected: Objects::AttachedTo, condition: None, modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)] }),\n    Ability::triggered(&Trigger::deals_damage(Subject::AttachedTo, Dealing::Combat, DealtTo::Player)).effect(&Effect::LoseLife { player: that_player(), amount: Amount::Half { of: &Amount::Life(that_player()), round_up: true } }),\n    Ability::equip(mana("{3}")),\n]).card()'
    )


def test_a_limit_may_be_the_life_gained() -> None:
    assert (
        expression("Celestine, the Living Saint")
        == 'Printed::CelestineTheLivingSaint.keywords(Keywords::FLYING.union(Keywords::LIFELINK)).abilities(&[\n    Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).where_x().target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You), Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Amount(&Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn)))]))).effect(&return_to_battlefield(target())),\n]).flavor_words(&[FlavorWord::new(0, "Healing Tears")]).card()'
    )


def test_that_creatures_power_is_the_sacrificed_ones() -> None:
    assert (
        expression("Twisted Justice")
        == "Printed::TwistedJustice.abilities(&[\n    Ability::spell().says_you().target(&TargetSpec::player()).effect(&sequence(&[sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1), Effect::Draw { player: you(), count: Amount::Power(Objects::Sacrificed) }])),\n]).card()"
    )


def test_nontoken_creatures_destroyed_this_way_are_refused() -> None:
    assert rejection("Ceaseless Conflict") == {"qty:FilteredTrackedSetSize.filter"}


def test_an_equal_or_lesser_mana_value_is_refused() -> None:
    assert rejection("Puca's Mischief") == {"properties:CmcLE@wording"}


def test_a_discarded_cards_mana_value_is_read() -> None:
    assert "Amount::ManaValue(Objects::Paid(CostAction::Discard))" in expression(
        "Mercurial Chemister"
    )
