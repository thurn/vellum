// Generated from the card store by `just card header`: notes go below the end marker.
//! Defenestrate {2}{B}
//! Instant
//!
//! Destroy target creature without flying.
// End of the generated card header.
// Provisional (unread c3546f00ea7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Defenestrate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
