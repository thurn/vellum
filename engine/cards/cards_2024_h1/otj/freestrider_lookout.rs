// Generated from the card store by `just card header`: notes go below the end marker.
//! Freestrider Lookout {2}{G}
//! Creature — Human Rogue, 3/3
//!
//! Reach
//! Whenever you commit a crime, look at the top five cards of your library. You may put a land card
//! from among them onto the battlefield tapped. Put the rest on the bottom of your library in a
//! random order. This ability triggers only once each turn. (Targeting opponents, anything they
//! control, and/or cards in their graveyards is a crime.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreestriderLookout
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
        .triggers_once_each_turn()
        .effect(&dig_choose(
            you(),
            5,
            &Choose {
                count: 1,
                up_to: true,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Battlefield { tapped: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        ))])
    .card();
