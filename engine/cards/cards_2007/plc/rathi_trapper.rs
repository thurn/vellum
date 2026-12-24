// Generated from the card store by `just card header`: notes go below the end marker.
//! Rathi Trapper {1}{B}
//! Creature — Human Rebel Rogue, 1/2
//!
//! {B}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 136bb5ee0001, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RathiTrapper
    .abilities(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
    )
    .card();
