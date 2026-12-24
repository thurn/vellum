// Generated from the card store by `just card header`: notes go below the end marker.
//! Cancel {1}{U}{U}
//! Instant
//!
//! Counter target spell.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cancel
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
