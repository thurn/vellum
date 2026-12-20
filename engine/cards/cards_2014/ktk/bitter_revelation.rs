// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitter Revelation {3}{B}
//! Sorcery
//!
//! Look at the top four cards of your library. Put two of them into your hand and the rest into
//! your graveyard. You lose 2 life.
// End of the generated card header.
// Phase draft 022aa2aa9fd7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterRevelation
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_choose(
            you(),
            4,
            &Choose {
                count: 2,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
            },
            LibraryRest::Graveyard,
        ),
        lose_life(you(), 2),
    ]))])
    .card();
