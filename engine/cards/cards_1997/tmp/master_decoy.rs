// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Decoy {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 26afeb5dd66c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterDecoy
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
