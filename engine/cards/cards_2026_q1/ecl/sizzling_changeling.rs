// Generated from the card store by `just card header`: notes go below the end marker.
//! Sizzling Changeling {2}{R}
//! Creature — Shapeshifter, 3/2
//!
//! Changeling (This card is every creature type.)
//! When this creature dies, exile the top card of your library. Until the end of your next turn,
//! you may play that card.
// End of the generated card header.
// Provisional (unread 3c7434339d6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SizzlingChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        exile(top_of_library(&you(), 1)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .card();
