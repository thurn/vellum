// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Percussionist {R}
//! Artifact Creature — Monkey Toy, 1/1
//!
//! Haste
//! When this creature dies, exile the top card of your library. You may play it until the end of
//! your next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClockworkPercussionist
    .keywords(Keywords::HASTE)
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
