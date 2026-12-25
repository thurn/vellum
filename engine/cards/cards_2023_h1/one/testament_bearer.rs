// Generated from the card store by `just card header`: notes go below the end marker.
//! Testament Bearer {3}{B}
//! Creature — Phyrexian Warrior, 4/1
//!
//! When this creature dies, look at the top three cards of your library. Put one of them into your
//! hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (unread e6b4d324a997, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TestamentBearer
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&dig_choose(
        you(),
        3,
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
