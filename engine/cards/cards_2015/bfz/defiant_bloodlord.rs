// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Bloodlord {5}{B}{B}
//! Creature — Vampire, 4/5
//!
//! Flying
//! Whenever you gain life, target opponent loses that much life.
// End of the generated card header.
// Provisional (unread fd00437c2a22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefiantBloodlord
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .target(&TargetSpec::opponent())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: Amount::Carried,
        })])
    .card();
