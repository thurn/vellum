// Generated from the card store by `just card header`: notes go below the end marker.
//! Commune with Evil {2}{B}
//! Sorcery
//!
//! Look at the top four cards of your library. Put one of them into your hand and the rest into
//! your graveyard. You gain 3 life.
// End of the generated card header.
// Phase draft d6a52f633460: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommuneWithEvil
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_choose(
            you(),
            4,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
            },
            LibraryRest::Graveyard,
        ),
        gain_life(you(), 3),
    ]))])
    .card();
