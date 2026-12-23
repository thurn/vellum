// Generated from the card store by `just card header`: notes go below the end marker.
//! Tapping at the Window {1}{G}
//! Sorcery
//!
//! Look at the top three cards of your library. You may reveal a creature card from among them and
//! put it into your hand. Put the rest into your graveyard.
//! Flashback {2}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 81b63f463965: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TappingAtTheWindow
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        3,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::Types(Types::CREATURE),
            to: PutTo::Hand { reveal: true },
        },
        LibraryRest::Graveyard,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{G}"),
        parts: &[],
    }])
    .card();
