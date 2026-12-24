// Generated from the card store by `just card header`: notes go below the end marker.
//! Bedevil {B}{B}{R}
//! Instant
//!
//! Destroy target artifact, creature, or planeswalker.
// End of the generated card header.
// Provisional (unread 8f24cc714e1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bedevil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
