// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Void {3}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread 365671fdbd3d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheVoid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
