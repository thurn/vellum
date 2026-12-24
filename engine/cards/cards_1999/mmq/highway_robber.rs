// Generated from the card store by `just card header`: notes go below the end marker.
//! Highway Robber {2}{B}{B}
//! Creature — Human Mercenary, 2/2
//!
//! When this creature enters, target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 9a73b394fd3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighwayRobber
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
