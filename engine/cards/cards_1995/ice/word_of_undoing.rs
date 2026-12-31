// Generated from the card store by `just card header`: notes go below the end marker.
//! Word of Undoing {U}
//! Instant
//!
//! Return target creature and all white Auras you own attached to it to their owners' hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordOfUndoing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(Objects::And(
            &target(),
            &permanents(Filter::All(&[
                Filter::Colors(Colors::WHITE),
                Filter::Subtype(Subtype::Aura),
                Filter::Owned(&Players::You),
                Filter::AttachedTo(&target()),
            ])),
        )))])
    .card();
