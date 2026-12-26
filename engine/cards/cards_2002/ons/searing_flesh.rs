// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Flesh {6}{R}
//! Sorcery
//!
//! Searing Flesh deals 7 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (unread 0e50e00ae986, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingFlesh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(7))])
    .card();
