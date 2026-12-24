// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakmor Ghoul {2}{B}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature enters, target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread b75ec5acd64a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakmorGhoul
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
