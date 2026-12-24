// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodwaters {4}{U}{U}
//! Sorcery
//!
//! Return up to two target creatures to their owners' hands.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 11dba0e9fc2e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
