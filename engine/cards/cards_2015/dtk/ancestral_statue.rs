// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Statue {4}
//! Artifact Creature — Golem, 3/4
//!
//! When this creature enters, return a nonland permanent you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 52639b636eb9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralStatue
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(
                Zone::Battlefield,
                &you(),
                Filter::Not(&Filter::Types(Types::LAND)),
            ),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
