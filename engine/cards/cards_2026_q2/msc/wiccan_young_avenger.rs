// Generated from the card store by `just card header`: notes go below the end marker.
//! Wiccan, Young Avenger {3}{R}
//! Legendary Creature — Mutant Warlock Hero, 3/3
//!
//! Whenever you cast a noncreature spell, exile the top card of your library. Until your next end
//! step, you may play that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WiccanYoungAvenger
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
