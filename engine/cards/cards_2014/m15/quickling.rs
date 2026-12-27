// Generated from the card store by `just card header`: notes go below the end marker.
//! Quickling {1}{U}
//! Creature — Faerie Rogue, 2/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! When this creature enters, sacrifice it unless you return another creature you control to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread b3ebbfa9cdd7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quickling
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Prompt::new(Purpose::ReturnToHandCost)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
