// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorging Vulture {2}{B}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, mill four cards. You gain 1 life for each creature card milled this
//! way. (To mill four cards, put the top four cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorgingVulture
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        mill(you(), 4),
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&Objects::Matching(
                &Objects::Those,
                Filter::Types(Types::CREATURE),
            )),
        },
    ]))])
    .card();
