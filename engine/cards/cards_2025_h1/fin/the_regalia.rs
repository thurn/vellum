// Generated from the card store by `just card header`: notes go below the end marker.
//! The Regalia {4}
//! Legendary Artifact — Vehicle, 4/4
//!
//! Haste
//! Whenever The Regalia attacks, reveal cards from the top of your library until you reveal a land
//! card. Put that card onto the battlefield tapped and the rest on the bottom of your library in a
//! random order.
//! Crew 1
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheRegalia
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&reveal_until_then(
            you(),
            land(),
            &Revealed {
                found: PutTo::Battlefield { tapped: true },
                rest: LibraryRest::Bottom(LibraryOrder::Random),
                matches: 1,
            },
        )),
        Ability::crew(1),
    ])
    .card();
