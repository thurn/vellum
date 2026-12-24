// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavony Trapper {W}
//! Creature — Human Soldier, 0/2
//!
//! {2}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 019a06c9ca80, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GavonyTrapper
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
