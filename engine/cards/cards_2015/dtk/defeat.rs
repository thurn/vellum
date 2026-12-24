// Generated from the card store by `just card header`: notes go below the end marker.
//! Defeat {1}{B}
//! Sorcery
//!
//! Destroy target creature with power 2 or less.
// End of the generated card header.
// Provisional (unread 408182701512, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Defeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        ))
        .effect(&destroy(target()))])
    .card();
