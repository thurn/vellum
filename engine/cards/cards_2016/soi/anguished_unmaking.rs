// Generated from the card store by `just card header`: notes go below the end marker.
//! Anguished Unmaking {1}{W}{B}
//! Instant
//!
//! Exile target nonland permanent. You lose 3 life.
// End of the generated card header.
// Provisional (unread ee40e9bf124c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnguishedUnmaking
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[exile(target()), lose_life(you(), 3)]))])
    .card();
