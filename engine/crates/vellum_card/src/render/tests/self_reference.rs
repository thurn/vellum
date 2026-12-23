//! When a trigger supplies the antecedent of "it", and when the instruction needs the
//! source's name to distinguish it from another object.

use super::{one_face, render, render_ability};
use crate::characteristics::{Subtype, Subtypes};
use crate::continuous::{Duration, Modification};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players, Recipients};
use crate::prelude::{
    Ability, CardDef, Face, TargetSpec, Trigger, Types, add_counters, attach, creature_you_control,
    deal_damage_to_any_target, mana, modify, permanents, return_to_hand, sacrifice, sequence,
    target, this, unless_pays, when_enters, whenever_attacks, you,
};
use crate::{CounterKind, Filter, SpecIx};

#[test]
fn an_attack_trigger_that_pumps_its_creature_says_it() {
    static PUMP: Effect = modify(
        Objects::This,
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    );
    static CARD: CardDef = one_face(
        "Test Borderland Marauder",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[whenever_attacks(&PUMP)])],
    );
    assert_eq!(
        render(&CARD),
        "Whenever this creature attacks, it gets +2/+0 until end of turn."
    );
}

#[test]
fn an_enters_trigger_that_sacrifices_its_land_unless_paid_says_it() {
    static SACRIFICE: Effect = sacrifice(this());
    static UNLESS: Effect = unless_pays(&SACRIFICE, you(), mana("{1}"));
    static CARD: CardDef = one_face(
        "Test Gateway Plaza",
        &[Face::EMPTY
            .types(Types::LAND)
            .abilities(&[when_enters(&UNLESS)])],
    );
    assert_eq!(
        render(&CARD),
        "When this land enters, sacrifice it unless you pay {1}."
    );
}

#[test]
fn a_damage_source_after_a_target_trigger_keeps_its_name() {
    static DAMAGE: Effect = deal_damage_to_any_target(2);
    static ANY: TargetSpec = TargetSpec::any_target();
    static CARD: CardDef = one_face(
        "Test Giant",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL)
                .effect(&DAMAGE)
                .target(&ANY)])],
    );
    assert_eq!(
        render(&CARD),
        "Whenever this creature becomes the target of a spell, this creature deals 2 damage to any target."
    );
}

#[test]
fn equipment_attaches_itself_and_keeps_its_name_after_the_target() {
    static HOST: TargetSpec = TargetSpec::permanent(creature_you_control());
    static ATTACH: Effect = attach(this(), target());
    static COUNTER: Effect = add_counters(this(), CounterKind::PlusOne, 1);
    static STEPS: Effect = sequence(&[ATTACH, COUNTER]);
    static CARD: CardDef = one_face(
        "Test Equipment",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .subtypes(Subtypes::of(&[Subtype::Equipment]))
            .abilities(&[
                when_enters(&ATTACH).target(&HOST),
                when_enters(&STEPS).target(&HOST),
            ])],
    );
    assert_eq!(
        render(&CARD),
        "When this Equipment enters, attach it to target creature you control.\n\
         When this Equipment enters, attach it to target creature you control. Put a +1/+1 \
         counter on this Equipment."
    );
}

#[test]
fn a_dying_creature_returns_itself_to_its_owners_hand() {
    static RETURN: Effect = return_to_hand(this());
    static CARD: CardDef = one_face(
        "Test Phoenix",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::triggered(&Trigger::DIES).effect(&RETURN)])],
    );
    assert_eq!(
        render(&CARD),
        "When this creature dies, return it to its owner's hand."
    );
}

#[test]
fn a_combat_damage_trigger_distinguishes_the_source_from_the_recipient() {
    static TO_OPPONENT: Trigger =
        Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent);
    static DAMAGE: Effect = Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Carried,
    };
    static PLANESWALKER: TargetSpec = TargetSpec::permanent(Filter::Types(Types::PLANESWALKER));
    assert_eq!(
        render_ability(
            &Ability::triggered(&TO_OPPONENT)
                .effect(&DAMAGE)
                .target(&PLANESWALKER)
        ),
        "Whenever this permanent deals combat damage to an opponent, it deals that much damage to target planeswalker."
    );
    assert_eq!(
        render_ability(
            &Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
                .effect(&DAMAGE)
                .target(&PLANESWALKER)
        ),
        "Whenever this permanent deals combat damage to a creature, this permanent deals that much damage to target planeswalker."
    );
}

#[test]
fn self_counters_keep_the_sources_name_after_an_intervening_condition() {
    static COUNTER: Effect = add_counters(this(), CounterKind::PlusOne, 1);
    static AN_ARTIFACT: Condition = Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    );
    let ability = Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&COUNTER);
    assert_eq!(
        render_ability(&ability),
        "Whenever this permanent deals combat damage to a player, put a +1/+1 counter on it."
    );
    assert_eq!(
        render_ability(&ability.only_if(&AN_ARTIFACT)),
        "Whenever this permanent deals combat damage to a player, if you control an artifact, put a +1/+1 counter on this permanent."
    );
}

/// An ability that a permanent grants names that permanent, whichever object has the ability:
/// Trusty Boomerang's "Return Trusty Boomerang to its owner's hand."
#[test]
fn a_granted_ability_says_the_name_of_what_granted_it() {
    use crate::cost::{Cost, CostPart};
    use crate::effect::build::granter;
    static GRANTED: Ability = Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
        .effect(&return_to_hand(granter()));
    static BOOMERANG: CardDef = one_face("Trusty Boomerang", &[Face::EMPTY.types(Types::ARTIFACT)]);
    assert_eq!(
        crate::render::render_granted_ability(
            &BOOMERANG,
            crate::FaceIx::FRONT,
            &GRANTED,
            &crate::Words::NONE,
        ),
        "{1}, {T}: Return Trusty Boomerang to its owner's hand."
    );
}
