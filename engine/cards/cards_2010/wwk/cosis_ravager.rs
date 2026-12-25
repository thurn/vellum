// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosi's Ravager {3}{R}
//! Creature — Elemental, 2/2
//!
//! Landfall — Whenever a land you control enters, you may have this creature deal 1 damage to
//! target player or planeswalker.
// End of the generated card header.
// Provisional (unread 8461ce332197, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CosisRavager
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&may(you(), &deal_damage_to_any_target(1)))])
    .card();
