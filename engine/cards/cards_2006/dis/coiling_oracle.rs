// Generated from the card store by `just card header`: notes go below the end marker.
//! Coiling Oracle {G}{U}
//! Creature — Snake Elf Druid, 1/1
//!
//! When this creature enters, reveal the top card of your library. If it's a land card, put it onto
//! the battlefield. Otherwise, put that card into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoilingOracle
    .abilities(&[when_enters(&sequence(&[
        reveal(top_of_library(&you(), 1)),
        if_else(
            Condition::Is(those(), Filter::Types(Types::LAND)),
            &put_onto_battlefield(&onto_battlefield(those())),
            &return_to_hand(those()),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
