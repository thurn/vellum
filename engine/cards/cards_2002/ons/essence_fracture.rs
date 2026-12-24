// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Fracture {3}{U}{U}
//! Sorcery
//!
//! Return two target creatures to their owners' hands.
//! Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 094247189b0e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceFracture
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_hand(target())),
        Ability::cycling(mana("{2}{U}")),
    ])
    .card();
