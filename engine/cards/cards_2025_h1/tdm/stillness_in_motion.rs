// Generated from the card store by `just card header`: notes go below the end marker.
//! Stillness in Motion {1}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, mill three cards. Then if your library has no cards in it,
//! exile this enchantment and put five cards from your graveyard on top of your library in any
//! order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIBRARY_IS_EMPTY: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Library,
        filter: yours(),
    }),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::StillnessInMotion
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            mill(you(), 3),
            if_then(
                LIBRARY_IS_EMPTY,
                &sequence(&[
                    exile(this()),
                    choose_cards_among(you(), graveyard_of(&Players::You), 5),
                    put_into_library(those(), LibraryPosition::TopAnyOrder),
                ]),
            ),
        ])),
    ])
    .card();
