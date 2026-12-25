// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldwarden's Helm {2}{W}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature gets +0/+1.
//! Equip {1}{W} ({1}{W}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::GoldwardensHelm
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::equip(mana("{1}{W}")),
    ])
    .card()
    .creating(&[&REBEL]);
