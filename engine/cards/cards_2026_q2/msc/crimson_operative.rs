// Generated from the card store by `just card header`: notes go below the end marker.
//! Crimson Operative {3}{R}
//! Artifact Creature — Human Villain, 3/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, exile the top card of your library. Until the end of your next turn,
//! you may play that card.
// End of the generated card header.
// Provisional (unread 269a20009ed7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrimsonOperative
    .abilities(&[
        Ability::prowess(),
        when_enters(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
