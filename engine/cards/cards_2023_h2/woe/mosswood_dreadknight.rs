// Generated from the card store by `just card header`: notes go below the end marker.
//! Mosswood Dreadknight {1}{G}
//! Creature — Human Knight, 3/2
//!
//! Trample
//! When this creature dies, you may cast it from your graveyard as an Adventure until the end of
//! your next turn.
//!
//! Dread Whispers {1}{B}
//! Sorcery — Adventure
//!
//! You draw a card and you lose 1 life. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MosswoodDreadknight,
    PrintedShape::MosswoodDreadknight,
    &[
        Printed::MosswoodDreadknight
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::triggered(&Trigger::DIES).effect(&permit_cast(
                you(),
                // "Your graveyard" is its owner's, so whoever controlled a card that they don't own
                // may not cast it.
                Objects::Matching(
                    &Objects::TriggeredOnIn(Zone::Graveyard),
                    Filter::Owned(&Players::You),
                ),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.as_an_adventure(),
            ))]),
        Printed::DreadWhispers.abilities(&[
            Ability::spell().effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))
        ]),
    ],
);
