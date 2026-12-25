// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Empath {3}{G}
//! Creature — Elf Shaman, 2/2
//!
//! When this creature enters, scry 2, then reveal the top card of your library. If it's a creature
//! card, put it into your hand. (To scry 2, look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 63372d78a7c1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarEmpath
    .abilities(&[when_enters(&sequence(&[
        scry(you(), 2),
        reveal(top_of_library(&you(), 1)),
        if_then(
            Condition::Is(those(), Filter::Types(Types::CREATURE)),
            &return_to_hand(those()),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
