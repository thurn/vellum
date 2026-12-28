// Generated from the card store by `just card header`: notes go below the end marker.
//! Riddles in the Dark {2}{U}
//! Instant
//!
//! Look at the top four cards of your library and separate them into a face-down pile and a face-up
//! pile. An opponent chooses one of the piles. Put that pile into your hand and the other into your
//! graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiddlesInTheDark
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(4),
        take: Taken::FaceDownPile {
            chooser: &Players::EachOpponent,
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
