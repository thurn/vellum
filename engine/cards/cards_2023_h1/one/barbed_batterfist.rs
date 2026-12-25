// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Batterfist {1}{R}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature gets +1/-1.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::BarbedBatterfist
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, -1)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card()
    .creating(&[&REBEL]);
