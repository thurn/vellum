// Generated from the card store by `just card header`: notes go below the end marker.
//! Winds of Rebuke {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. Each player mills two cards.
// End of the generated card header.
// Provisional (unread 13a3ce3da9d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindsOfRebuke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            mill(each_player(), 2),
        ]))])
    .card();
