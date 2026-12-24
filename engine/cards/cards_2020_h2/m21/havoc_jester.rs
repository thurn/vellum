// Generated from the card store by `just card header`: notes go below the end marker.
//! Havoc Jester {4}{R}
//! Creature — Devil, 5/5
//!
//! Whenever you sacrifice a permanent, this creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread faf07b528600, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavocJester
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Any)) },
    )
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
