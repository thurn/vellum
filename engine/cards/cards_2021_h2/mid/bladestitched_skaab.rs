// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladestitched Skaab {U}{B}
//! Creature — Zombie Soldier, 2/3
//!
//! Other Zombies you control get +1/+0.
// End of the generated card header.
// Provisional (unread db9f7201f580, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladestitchedSkaab
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Zombie),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
