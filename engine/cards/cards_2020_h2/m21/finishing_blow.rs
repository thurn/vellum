// Generated from the card store by `just card header`: notes go below the end marker.
//! Finishing Blow {4}{B}
//! Instant
//!
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 1ad3635c42cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinishingBlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
