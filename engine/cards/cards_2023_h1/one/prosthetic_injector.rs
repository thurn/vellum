// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosthetic Injector {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+2 and has toxic 1. (Players dealt combat damage by equipped creature
//! also get a poison counter.)
//! Equip {1}
// End of the generated card header.
// Provisional (unread ccde4dc2893f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProstheticInjector
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2), Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::toxic(1)])
    .card();
