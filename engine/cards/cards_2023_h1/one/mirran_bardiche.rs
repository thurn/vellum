// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirran Bardiche {4}{W}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+1 and has vigilance.
//! Equip {3}{W} ({3}{W}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::MirranBardiche
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip(mana("{3}{W}")),
    ])
    .card()
    .creating(&[&REBEL]);
