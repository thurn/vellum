// Generated from the card store by `just card header`: notes go below the end marker.
//! Nagging Thoughts {1}{U}
//! Sorcery
//!
//! Look at the top two cards of your library. Put one of them into your hand and the other into
//! your graveyard.
//! Madness {1}{U} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread fffe997ee39a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaggingThoughts
    .abilities(&[
        Ability::spell().effect(&dig_choose(
            you(),
            2,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{U}"))])
    .card();
