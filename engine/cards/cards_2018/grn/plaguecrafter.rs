// Generated from the card store by `just card header`: notes go below the end marker.
//! Plaguecrafter {2}{B}
//! Creature — Human Shaman, 3/2
//!
//! When this creature enters, each player sacrifices a creature or planeswalker of their choice.
//! Each player who can't discards a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plaguecrafter
    .abilities(&[when_enters(&sequence(&[
        sacrifice_chosen(
            each_player(),
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            1,
        ),
        discard(Players::Unable, 1),
    ]))])
    .card();
