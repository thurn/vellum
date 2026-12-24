// Generated from the card store by `just card header`: notes go below the end marker.
//! Anep, Vizier of Hazoret {2}{R}
//! Legendary Creature — Jackal Warrior, 4/2
//!
//! Trample
//! You may exert Anep as it attacks. When you do, exile the top two cards of your library. Until
//! the end of your next turn, you may play those cards. (An exerted creature won't untap during
//! your next untap step.)
// End of the generated card header.
// Provisional (unread 75a3628f451f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnepVizierOfHazoret
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
