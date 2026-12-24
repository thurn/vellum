// Generated from the card store by `just card header`: notes go below the end marker.
//! Sephiroth's Intervention {3}{B}
//! Instant
//!
//! Destroy target creature. You gain 2 life.
// End of the generated card header.
// Provisional (unread 27bcdbc6cc6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SephirothsIntervention
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), gain_life(you(), 2)]))])
    .card();
