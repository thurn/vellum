//! A trigger that names its own object says "it" for that object in the instruction that
//! follows (Borderland Marauder, Gateway Plaza), and keeps a name that refers to a
//! different object or to a damage source.

use super::{one_face, render};
use crate::continuous::{Duration, Modification};
use crate::effect::{Effect, Objects};
use crate::prelude::{
    Ability, CardDef, Face, TargetSpec, Trigger, Types, deal_damage_to_any_target, mana, modify,
    sacrifice, this, unless_pays, when_enters, whenever_attacks, you,
};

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
