// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Sovereign {3}{B}{B}
//! Creature — Vampire Noble, 3/4
//!
//! Flying
//! When this creature enters, target opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (unread 1bfb2e811af7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireSovereign
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            gain_life(you(), 3),
        ]))])
    .card();
