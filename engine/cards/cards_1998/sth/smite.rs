// Generated from the card store by `just card header`: notes go below the end marker.
//! Smite {W}
//! Instant
//!
//! Destroy target blocked creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Blocked,
        ])))
        .effect(&destroy(target()))])
    .card();
