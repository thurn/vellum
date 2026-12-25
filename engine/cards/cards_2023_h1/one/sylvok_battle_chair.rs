// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvok Battle-Chair {4}{G}{G}
//! Artifact — Equipment
//!
//! For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach
//! this to it.)
//! Equipped creature gets +4/+4 and has trample.
//! Equip {5}{G}{G}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{REBEL, for_mirrodin};

pub static CARD: CardDef = Printed::SylvokBattleChair
    .abilities(&[
        for_mirrodin(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{5}{G}{G}")),
    ])
    .card()
    .creating(&[&REBEL]);
