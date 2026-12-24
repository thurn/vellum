// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinal Villain {2}{R}
//! Creature — Beast, 1/2
//!
//! {T}: Destroy target blue creature.
// End of the generated card header.
// Provisional (unread 59826967df51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinalVillain
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
        ))
        .effect(&destroy(target()))])
    .card();
