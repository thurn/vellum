// Generated from the card store by `just card header`: notes go below the end marker.
//! Ley Druid {2}{G}
//! Creature — Human Druid, 1/1
//!
//! {T}: Untap target land.
// End of the generated card header.
// Provisional (unread 90cb7e9e1a78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeyDruid
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
