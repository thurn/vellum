// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyaging Satyr {1}{G}
//! Creature — Satyr Druid, 1/2
//!
//! {T}: Untap target land.
// End of the generated card header.
// Provisional (unread 6c0a921c7ff0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyagingSatyr
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
