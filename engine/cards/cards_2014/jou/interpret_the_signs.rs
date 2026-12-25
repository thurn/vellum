// Generated from the card store by `just card header`: notes go below the end marker.
//! Interpret the Signs {5}{U}
//! Sorcery
//!
//! Scry 3, then reveal the top card of your library. Draw cards equal to that card's mana value.
//! (To scry 3, look at the top three cards of your library, then put any number of them on the
//! bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 67c5ca0c1a03, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InterpretTheSigns
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 3),
        reveal(top_of_library(&you(), 1)),
        Effect::Draw {
            player: you(),
            count: Amount::ManaValue(those()),
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
