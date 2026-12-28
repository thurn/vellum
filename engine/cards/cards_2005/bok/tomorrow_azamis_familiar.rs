// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomorrow, Azami's Familiar {5}{U}
//! Legendary Creature — Spirit, 1/5
//!
//! If you would draw a card, look at the top three cards of your library instead. Put one of those
//! cards into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomorrowAzamisFamiliar
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::You)).effect(&dig(
            you(),
            3,
            taken_into_hand(1),
            LibraryOrder::Any,
        )),
    ])
    .card();
