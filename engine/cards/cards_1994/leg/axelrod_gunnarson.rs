// Generated from the card store by `just card header`: notes go below the end marker.
//! Axelrod Gunnarson {4}{B}{B}{R}{R}
//! Legendary Creature — Giant, 5/5
//!
//! Trample
//! Whenever a creature dealt damage by Axelrod Gunnarson this turn dies, you gain 1 life and
//! Axelrod Gunnarson deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread e8849de48a1d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::AxelrodGunnarson
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            gain_life(you(), 1),
            deal_damage_to_any_target(1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();
