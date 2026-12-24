// Generated from the card store by `just card header`: notes go below the end marker.
//! Hubris {1}{U}
//! Instant
//!
//! Return target creature and all Auras attached to it to their owners' hands.
// End of the generated card header.
// Provisional (unread 300e46e0ed22, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hubris
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(Objects::And(
            &target(),
            &permanents(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&target()),
            ])),
        )))])
    .card();
