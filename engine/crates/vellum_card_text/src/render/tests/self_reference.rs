//! When a trigger supplies the antecedent of "it", and when the instruction needs the
//! source's name to distinguish it from another object.

use super::{one_face, render, render_ability};
use crate::characteristics::{Subtype, Subtypes};
use crate::continuous::{Duration, Modification};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players, Recipients};
use crate::prelude::{
    Ability, CardDef, Face, TargetSpec, Trigger, Types, add_counters, attach, controller_of,
    creature_you_control, deal_damage_to, deal_damage_to_any_target, destroy, mana, modify,
    permanents, reflexive_always, return_to_hand, sacrifice, sequence, skip_next_untap, target,
    this, unless_pays, when_enters, whenever_attacks, you,
};
use crate::{CounterKind, Filter, SpecIx, Subject, TargetKind, TriggerEvent};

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
fn a_trigger_that_names_itself_as_its_reflexive_ability_ends() {
    // No game can carry this out, and the definition check refuses it. A draft is rendered
    // before anything checks it, so the text must still end.
    static SELF: Effect = sequence(&[reflexive_always(0), reflexive_always(0)]);
    static CARD: CardDef = CardDef {
        name: "Test Loop",
        shape: crate::definition::Shape::Single,
        faces: &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[when_enters(&SELF)])],
        tokens: &[],
    };
    assert!(render(&CARD).contains("without end"));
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

/// Firemaw Kavu: the trigger has named the creature, so what it does says "it".
#[test]
fn a_leaves_trigger_about_its_creature_deals_damage_as_it() {
    static DAMAGE: Effect = Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(4),
    };
    static SPEC: TargetSpec = TargetSpec::creature();
    static LEAVES: Trigger = Trigger::of(TriggerEvent::Leaves, Subject::This);
    static CARD: CardDef = one_face(
        "Test Kavu",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::triggered(&LEAVES).target(&SPEC).effect(&DAMAGE)])],
    );
    assert_eq!(
        render(&CARD),
        "When this creature leaves the battlefield, it deals 4 damage to target creature."
    );
}

/// Aether Flash: nothing else is named that "it" could mean.
#[test]
fn a_trigger_about_any_creature_entering_calls_it_it() {
    static DAMAGE: Effect = Effect::DealDamage {
        to: Recipients::Permanents(Objects::TriggeredOn),
        amount: Amount::Fixed(2),
    };
    static ENTERS: Trigger = Trigger::of(
        TriggerEvent::Enters,
        Subject::A(Filter::Types(Types::CREATURE)),
    );
    static CARD: CardDef = one_face(
        "Test Flash",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&ENTERS).effect(&DAMAGE)])],
    );
    assert_eq!(
        render(&CARD),
        "Whenever a creature enters, this enchantment deals 2 damage to it."
    );
}

/// Mugging: the sentence after damage to a creature calls it "that creature", and Armored
/// Armadillo's amount, read after the ability names the object, is "its".
#[test]
fn a_named_creature_is_that_creature_after_damage_and_its_after_its_name() {
    static SPEC: TargetSpec = TargetSpec::creature();
    static SEQ: Effect = sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        },
        Effect::Untap(target()),
    ]);
    static PUMP: Effect = modify(
        Objects::This,
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    );
    static SELF: Effect = sequence(&[PUMP, Effect::Untap(Objects::This)]);
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&SEQ)),
        "This spell deals 2 damage to target creature. Untap that creature."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&SELF)),
        "This spell gets +1/+0 until end of turn. Untap it."
    );
}

#[test]
fn damage_to_a_destroyed_lands_controller_names_the_land() {
    static LAND: TargetSpec = TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND));
    static DESTROY_AND_BURN: Effect = sequence(&[
        destroy(target()),
        deal_damage_to(controller_of(target()), 2),
    ]);
    static CARD: CardDef = one_face(
        "Test Melt",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().target(&LAND).effect(&DESTROY_AND_BURN)])],
    );
    assert_eq!(
        render(&CARD),
        "Destroy target land. Test Melt deals 2 damage to that land's controller."
    );
}

#[test]
fn a_creature_an_opponent_controls_is_that_creature_when_it_stays_tapped() {
    static THEIRS: TargetSpec = TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    );
    static FREEZE: Effect = sequence(&[Effect::Tap(target()), skip_next_untap(target())]);
    static CARD: CardDef = one_face(
        "Test Lynx",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[when_enters(&FREEZE).target(&THEIRS)])],
    );
    assert_eq!(
        render(&CARD),
        "When this creature enters, tap target creature an opponent controls. That creature \
         doesn't untap during its controller's next untap step."
    );
}
