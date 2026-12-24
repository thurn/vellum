// Generated from the card store by `just card header`: notes go below the end marker.
//! Ostiary Thrull {3}{B}
//! Creature — Thrull, 2/2
//!
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread e94036e4dc5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OstiaryThrull
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
