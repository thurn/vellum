// Generated from the card store by `just card header`: notes go below the end marker.
//! Sephiroth's Intervention {3}{B}
//! Instant
//!
//! Destroy target creature. You gain 2 life.
// End of the generated card header.
// Phase draft 27bcdbc6cc6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SephirothsIntervention
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
