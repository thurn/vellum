// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Cat {1}{B}
//! Creature — Zombie Cat, 1/1
//!
//! When this creature dies, target opponent discards a card at random.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackCat
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::opponent())
        .effect(&discard_at_random(target_player(), Amount::Fixed(1)))])
    .card();
