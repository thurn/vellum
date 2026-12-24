// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodwater Dam {3}
//! Artifact
//!
//! {X}{X}{1}, {T}: Tap X target lands.
// End of the generated card header.
// Provisional (unread cac88cf6542f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloodwaterDam
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{X}{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
