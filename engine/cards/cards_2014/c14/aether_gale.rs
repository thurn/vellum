// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Gale {3}{U}{U}
//! Sorcery
//!
//! Return six target nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (unread 4219512180ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherGale
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            6,
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
