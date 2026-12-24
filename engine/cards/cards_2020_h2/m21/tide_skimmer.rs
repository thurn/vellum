// Generated from the card store by `just card header`: notes go below the end marker.
//! Tide Skimmer {3}{U}
//! Creature — Drake, 2/3
//!
//! Flying
//! Whenever you attack with two or more creatures with flying, draw a card.
// End of the generated card header.
// Provisional (unread 450f6b903530, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TideSkimmer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]),
        Declared::at_least(2),
    ))
    .effect(&draw(you(), 1))])
    .card();
