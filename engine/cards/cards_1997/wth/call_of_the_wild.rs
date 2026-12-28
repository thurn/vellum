// Generated from the card store by `just card header`: notes go below the end marker.
//! Call of the Wild {2}{G}{G}
//! Enchantment
//!
//! {2}{G}{G}: Reveal the top card of your library. If it's a creature card, put it onto the
//! battlefield. Otherwise, put it into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallOfTheWild
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}{G}"))).effect(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            if_else(
                Condition::Is(those(), creature()),
                &put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
                &put_into_graveyard(those()),
            ),
        ])),
    ])
    .card();
