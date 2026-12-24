// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant's Machine {2}
//! Artifact
//!
//! {4}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 94568606f2dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrantsMachine
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
