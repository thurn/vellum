// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Fracture {3}{U}{U}
//! Sorcery
//!
//! Return two target creatures to their owners' hands.
//! Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 094247189b0e, rulings, ui): `just set debt` says what is left to settle.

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
