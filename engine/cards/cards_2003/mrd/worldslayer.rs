// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldslayer {5}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, destroy all permanents other than
//! this Equipment.
//! Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Worldslayer
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&destroy(Objects::Other(&permanents(Filter::Any)))),
        Ability::equip(mana("{5}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
