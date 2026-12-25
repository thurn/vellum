// Generated from the card store by `just card header`: notes go below the end marker.
//! Abbot of Keral Keep {1}{R}
//! Creature — Human Monk, 2/1
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, exile the top card of your library. Until end of turn, you may play
//! that card.
// End of the generated card header.
// Provisional (unread c5eab9e6d132, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbbotOfKeralKeep
    .abilities(&[
        Ability::prowess(),
        when_enters(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
