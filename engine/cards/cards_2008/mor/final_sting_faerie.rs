// Generated from the card store by `just card header`: notes go below the end marker.
//! Final-Sting Faerie {3}{B}
//! Creature — Faerie Assassin, 2/2
//!
//! Flying
//! When this creature enters, destroy target creature that was dealt damage this turn.
// End of the generated card header.
// Provisional (unread af07c9b72e3b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalStingFaerie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
        ))
        .effect(&destroy(target()))])
    .card();
