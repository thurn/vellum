// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodwaters {4}{U}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owners' hands.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 11dba0e9fc2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Floodwaters
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_hand(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
