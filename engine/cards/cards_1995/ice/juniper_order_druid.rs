// Generated from the card store by `just card header`: notes go below the end marker.
//! Juniper Order Druid {2}{G}
//! Creature — Human Cleric Druid, 1/1
//!
//! {T}: Untap target land.
// End of the generated card header.
// Provisional (unread 051b8986d2c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JuniperOrderDruid
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
