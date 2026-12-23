// Generated from the card store by `just card header`: notes go below the end marker.
//! Harnesser of Storms {2}{R}
//! Creature — Otter Wizard, 1/4
//!
//! Whenever you cast a noncreature or Otter spell, you may exile the top card of your library.
//! Until end of turn, you may play that card. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONCREATURE_OR_OTTER_CAST: Trigger = Trigger::casts(
    Players::You,
    Filter::AnyOf(&[noncreature(), Filter::Subtype(Subtype::Otter)]),
);

pub static CARD: CardDef = Printed::HarnesserOfStorms
    .abilities(&[Ability::triggered(&NONCREATURE_OR_OTTER_CAST)
        .triggers_once_each_turn()
        .effect(&sequence(&[
            may(you(), &exile(top_of_library(&you(), 1))),
            if_then(
                if_you_do(),
                &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ),
        ]))])
    .card();
