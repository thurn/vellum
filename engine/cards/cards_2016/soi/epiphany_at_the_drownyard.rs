// Generated from the card store by `just card header`: notes go below the end marker.
//! Epiphany at the Drownyard {X}{U}
//! Instant
//!
//! Reveal the top X plus one cards of your library and separate them into two piles. An opponent
//! chooses one of those piles. Put that pile into your hand and the other into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpiphanyAtTheDrownyard
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Plus(1, &Amount::X),
        take: Taken::RevealedPiles {
            chooser: &Players::EachOpponent,
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
