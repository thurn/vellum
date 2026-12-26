// Generated from the card store by `just card header`: notes go below the end marker.
//! Blossom Prancer {3}{G}{G}
//! Creature — Spirit, 4/4
//!
//! Reach
//! When this creature enters, look at the top five cards of your library. You may reveal a creature
//! or enchantment card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order. If you didn't put a card into your hand this way, you gain 4
//! life.
// End of the generated card header.
// Provisional (unread 0f5a75038cfb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlossomPrancer
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&sequence(&[
        dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]))),
            LibraryOrder::Random,
        ),
        if_then(Condition::Not(&Condition::Did), &gain_life(you(), 4)),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
