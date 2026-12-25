// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Caravan {4}{U}{U}
//! Creature — Human Soldier, 4/3
//!
//! Flying
//! {1}{U}{U}: Exile the top card of your library. Until end of turn, you may play that card.
//! (Reveal the card as you exile it.)
// End of the generated card header.
// Provisional (unread d0c53c967820, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialCaravan
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}{U}"))).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
