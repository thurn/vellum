// Generated from the card store by `just card header`: notes go below the end marker.
//! Blossom Dryad {2}{G}
//! Creature — Dryad, 2/2
//!
//! {T}: Untap target land.
// End of the generated card header.
// Provisional (unread 37d9c8f88f3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlossomDryad
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target()))])
    .card();
