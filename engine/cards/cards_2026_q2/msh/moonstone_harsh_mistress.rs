// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonstone, Harsh Mistress {3}{B}
//! Legendary Creature — Human Doctor Villain, 2/4
//!
//! Flying
//! Whenever you discard a card, you may exile that card from your graveyard. If you do, until the
//! end of your next turn, you may play that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A discarded card that went elsewhere is not in the graveyard to exile.
static EXILE_IT: Effect = exile(Objects::TriggeredOnIn(Zone::Graveyard));

pub static CARD: CardDef = Printed::MoonstoneHarshMistress
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&sequence(&[
            may(you(), &EXILE_IT),
            if_then(
                Condition::Did,
                &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ),
        ])),
    ])
    .card();
