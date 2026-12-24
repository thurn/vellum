// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Diviner {W}
//! Creature — Fox Cleric, 0/1
//!
//! {T}: Tap target Spirit.
// End of the generated card header.
// Provisional (unread 5ec71473a122, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsuneDiviner
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Spirit),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
