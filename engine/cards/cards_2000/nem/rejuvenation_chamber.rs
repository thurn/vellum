// Generated from the card store by `just card header`: notes go below the end marker.
//! Rejuvenation Chamber {3}
//! Artifact
//!
//! Fading 2 (This artifact enters with two fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! {T}: You gain 2 life.
// End of the generated card header.
// Provisional (unread 2d1ac35b6453, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RejuvenationChamber
    .abilities(&[
        Ability::fading(2),
        Ability::fading_upkeep(),
        Ability::activated(Cost::TAP).effect(&gain_life(you(), 2)),
    ])
    .card();
