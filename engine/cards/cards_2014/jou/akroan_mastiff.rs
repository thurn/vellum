// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Mastiff {3}{W}
//! Creature — Dog, 2/2
//!
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 2c6f672556ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanMastiff
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
