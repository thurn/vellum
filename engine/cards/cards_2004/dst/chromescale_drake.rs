// Generated from the card store by `just card header`: notes go below the end marker.
//! Chromescale Drake {6}{U}{U}{U}
//! Creature — Drake, 3/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
//! When this creature enters, reveal the top three cards of your library. Put all artifact cards
//! revealed this way into your hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (unread 79d5de60a703, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromescaleDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(3),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::Types(Types::ARTIFACT),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
    ])
    .card();
