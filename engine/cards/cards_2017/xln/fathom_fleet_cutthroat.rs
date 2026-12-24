// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Fleet Cutthroat {3}{B}
//! Creature — Human Pirate, 3/3
//!
//! When this creature enters, destroy target creature an opponent controls that was dealt damage
//! this turn.
// End of the generated card header.
// Provisional (unread b2070f847ace, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FathomFleetCutthroat
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::DealtDamageThisTurn,
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
