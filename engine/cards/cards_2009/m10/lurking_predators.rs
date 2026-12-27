// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Predators {4}{G}{G}
//! Enchantment
//!
//! Whenever an opponent casts a spell, reveal the top card of your library. If it's a creature
//! card, put it onto the battlefield. Otherwise, you may put that card on the bottom of your
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP: Objects = top_of_library(&Players::You, 1);

pub static CARD: CardDef = Printed::LurkingPredators
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&sequence(
            &[
                reveal(TOP),
                if_else(
                    Condition::Is(those(), creature()),
                    &put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
                    &may(you(), &put_into_library(those(), LibraryPosition::Bottom)),
                ),
            ],
        )),
    ])
    .card();
