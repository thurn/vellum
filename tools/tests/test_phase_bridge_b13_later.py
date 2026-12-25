"""What a later instruction calls "it" (`bridge/b13_later.py`), fed Phase's own JSON for each card."""

import copy
import json
from pathlib import Path
from typing import cast

from vellum_tools import draft

FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b13-later.json"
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


def test_its_controllers_untap_step_leaves_it_the_target() -> None:
    assert (
        expression("Ojutai's Breath")
        == "Printed::OjutaisBreath.abilities(&[\n    Ability::spell().target(&TargetSpec::creature()).effect(&sequence(&[Effect::Tap(target()), skip_next_untap(target())])),\n    Ability::rebound(),\n]).wordings(&[Wording::of(0).joined(&[Join::Stop]).refers(&[(0, Reference::It)])]).card()"
    )


def test_that_creature_is_the_tapped_target() -> None:
    assert (
        expression("Stitched Mangler")
        == "Printed::StitchedMangler.abilities(&[\n    Ability::replacing(&Replacement::ENTERS_TAPPED),\n    Ability::triggered(&Trigger::ENTERS).target(&TargetSpec::one(TargetKind::Permanent, Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::EachOpponent)]))).effect(&sequence(&[Effect::Tap(target()), skip_next_untap(target())])),\n]).wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature)), (2, Reference::It)])]).card()"
    )


def test_a_condition_about_the_target_keeps_it() -> None:
    assert (
        expression("Blacksmith's Skill")
        == "Printed::BlacksmithsSkill.abilities(&[\n    Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, Filter::Any)).effect(&sequence(&[modify(target(), &[Modification::AddKeywords(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))], Duration::EndOfTurn), if_then(Condition::Is(Objects::Target(SpecIx::new(0)), Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::CREATURE)])), &modify(target(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn))])),\n]).wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]).card()"
    )


def test_they_are_the_creatures_just_untapped() -> None:
    assert (
        expression("Join Shields")
        == "Printed::JoinShields.abilities(&[\n    Ability::spell().effect(&sequence(&[Effect::Untap(permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]))), modify(permanents(Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])), &[Modification::AddKeywords(Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE))], Duration::EndOfTurn)])),\n]).wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]).card()"
    )


def test_them_carries_through_a_change_of_control() -> None:
    assert (
        expression("Insurrection")
        == "Printed::Insurrection.abilities(&[\n    Ability::spell().effect(&sequence(&[Effect::Untap(permanents(Filter::Types(Types::CREATURE))), modify(permanents(Filter::Types(Types::CREATURE)), &[Modification::Control], Duration::EndOfTurn), modify(permanents(Filter::Types(Types::CREATURE)), &[Modification::AddKeywords(Keywords::HASTE)], Duration::EndOfTurn)])),\n]).wordings(&[Wording::of(0).joined(&[Join::And])]).card()"
    )


def test_it_is_this_creature_after_it_changed_itself() -> None:
    assert (
        expression("Necromancer's Familiar")
        == 'Printed::NecromancersFamiliar.keywords(Keywords::FLYING).abilities(&[\n    Ability::static_ability(&LayerSpec { affected: Objects::This, condition: Some(Condition::Compare(Amount::Count(&hand_of(&Players::You)), Comparison::Equal, Amount::Fixed(0))), modifications: &[Modification::AddKeywords(Keywords::LIFELINK)] }),\n    Ability::activated(Cost::of(mana("{B}"), &[CostPart::discard(Filter::Any)])).effect(&sequence(&[modify(this(), &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)], Duration::EndOfTurn), Effect::Tap(this())])),\n]).wordings(&[Wording::of(1).refers(&[(1, Reference::It)])]).flavor_words(&[FlavorWord::new(0, "Hellbent")]).card()'
    )


def test_that_creature_attacks_if_able() -> None:
    assert (
        expression("Bullwhip")
        == 'Printed::Bullwhip.abilities(&[\n    Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).target(&TargetSpec::creature()).effect(&sequence(&[Effect::DealDamage { to: Recipients::Permanents(target()), amount: Amount::Fixed(1) }, change_rule(&RuleChange { players: Players::You, what: Governed::MustAttack(target()), when: When::AsUsual }, Duration::EndOfTurn)])),\n]).wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])]).card()'
    )


def test_creatures_blocked_by_two_targets_are_refused() -> None:
    assert rejection("Triton Tactics") == {"CreateDelayedTrigger.effect@carried"}


def test_it_beside_a_triggering_land_is_refused() -> None:
    assert rejection("Strider, Ranger of the North") == {
        "target:ParentTarget@Conditional"
    }


def test_a_creature_named_after_a_payment_is_the_reflexive_target() -> None:
    drafted = expression("Skyrider Patrol")
    assert drafted.count("Trigger::REFLEXIVE") == 1
    assert (
        "add_counters(target(), CounterKind::PlusOne, 1), modify(target()," in drafted
    )
