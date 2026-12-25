// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonwing Glider {3}{R}{R}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+2 and has flying and haste.
//! Equip {3}{R}{R}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::DragonwingGlider
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
            ],
        }),
        Ability::equip(mana("{3}{R}{R}")),
    ])
    .card()
    .creating(&[&REBEL]);
