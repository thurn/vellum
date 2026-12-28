// Generated from the card store by `just card header`: notes go below the end marker.
//! Murmurs from Beyond {2}{U}
//! Instant — Arcane
//!
//! Reveal the top three cards of your library. An opponent chooses one of them. Put that card into
//! your graveyard and the rest into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::MurmursFromBeyond
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::You, 3)),
        choose(
            Players::EachOpponent,
            REVEALED,
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Graveyard, Place::Hand),
        ),
        put_into_graveyard(those()),
        return_to_hand(REVEALED),
    ]))])
    .card();
