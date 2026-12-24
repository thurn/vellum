// Generated from the card store by `just card header`: notes go below the end marker.
//! Horrid Vigor {1}{G}
//! Instant
//!
//! Target creature gains deathtouch and indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 1dafd3722a33, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorridVigor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
