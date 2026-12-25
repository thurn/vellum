// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroes for Hire {3}{R}{R}
//! Enchantment
//!
//! When this enchantment enters, create three Treasure tokens. (They're artifacts with "{T},
//! Sacrifice this token: Add one mana of any color.")
//! Sacrifice a Treasure: Exile the top card of your library. You may play it this turn.
// End of the generated card header.
// Provisional (unread 5d47b76fa907, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::HeroesForHire
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Treasure,
        ))]))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&TREASURE]);
