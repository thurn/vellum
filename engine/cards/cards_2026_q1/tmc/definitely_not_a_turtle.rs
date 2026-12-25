// Generated from the card store by `just card header`: notes go below the end marker.
//! Definitely Not a Turtle {3}
//! Creature — Mutant Ninja Turtle, 3/2
//!
//! When this creature dies, look at the top six cards of your library. You may reveal a land or
//! legendary Turtle card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread b6acf94a087e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefinitelyNotATurtle
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&dig(
        you(),
        6,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::LAND),
            Filter::All(&[
                Filter::Subtype(Subtype::Turtle),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        ]))),
        LibraryOrder::Random,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
