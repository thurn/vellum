// Generated from the card store by `just card header`: notes go below the end marker.
//! Undo {1}{U}{U}
//! Sorcery
//!
//! Return two target creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread d4d3da2112a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Undo
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .card();
