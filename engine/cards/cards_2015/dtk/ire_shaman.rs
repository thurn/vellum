// Generated from the card store by `just card header`: notes go below the end marker.
//! Ire Shaman {1}{R}
//! Creature — Orc Shaman, 2/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Megamorph {R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, exile the top card of your library. Until end of turn, you
//! may play that card.
// End of the generated card header.
// Provisional (unread fa66a32e2759, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IreShaman
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{R}")))])
    .card();
