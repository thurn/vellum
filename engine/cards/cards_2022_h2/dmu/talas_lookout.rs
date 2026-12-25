// Generated from the card store by `just card header`: notes go below the end marker.
//! Talas Lookout {2}{U}{U}
//! Creature — Human Pirate, 3/2
//!
//! Flying
//! When this creature dies, look at the top two cards of your library. Put one of them into your
//! hand and the other into your graveyard.
// End of the generated card header.
// Provisional (unread 5a448f563bf7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalasLookout
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&dig_choose(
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
    ))])
    .card();
