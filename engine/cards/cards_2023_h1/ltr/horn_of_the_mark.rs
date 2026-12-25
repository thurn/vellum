// Generated from the card store by `just card header`: notes go below the end marker.
//! Horn of the Mark {2}
//! Legendary Artifact
//!
//! Whenever two or more creatures you control attack a player, look at the top five cards of your
//! library. You may reveal a creature card from among them and put it into your hand. Put the rest
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::HornOfTheMark
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        Filter::Types(Types::CREATURE),
        Declared::at_least(2).at_player(),
    ))
    .effect(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
        LibraryOrder::Random,
    ))])
    .card();
