// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Helix {5}
//! Artifact
//!
//! {X}, {T}: Tap X target lands.
// End of the generated card header.
// Provisional (unread 7ef0e4bf6f12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasHelix
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
