// Generated from the card store by `just card header`: notes go below the end marker.
//! Candelabra of Tawnos {1}
//! Artifact
//!
//! {X}, {T}: Untap X target lands.
// End of the generated card header.
// Provisional (unread 212c8f0207e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CandelabraOfTawnos
    .abilities(
        &[Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target()))],
    )
    .card();
