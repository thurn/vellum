// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Fields {4}{R}
//! Sorcery
//!
//! Burning Fields deals 5 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread 95764d3b3c19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningFields
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(5))])
    .card();
