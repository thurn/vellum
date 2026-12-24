// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Transfixer {W}
//! Creature — Human Scout, 1/1
//!
//! {W}, {T}: Tap target artifact.
// End of the generated card header.
// Provisional (unread 124027ff2159, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokTransfixer
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&Effect::Tap(target()))],
    )
    .card();
