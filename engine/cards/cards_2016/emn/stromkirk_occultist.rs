// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromkirk Occultist {2}{R}
//! Creature — Vampire Horror, 3/2
//!
//! Trample
//! Whenever this creature deals combat damage to a player, exile the top card of your library.
//! Until end of turn, you may play that card.
//! Madness {1}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread b81b234613a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromkirkOccultist
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::madness(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .casting(&[CastingOption::Madness(mana("{1}{R}"))])
    .card();
