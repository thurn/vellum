// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Snare {U}
//! Sorcery
//!
//! Return target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 088a89ac548f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidSnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();
