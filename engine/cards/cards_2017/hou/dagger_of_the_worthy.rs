// Generated from the card store by `just card header`: notes go below the end marker.
//! Dagger of the Worthy {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has afflict 1. (Whenever it becomes blocked, defending player
//! loses 1 life.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread df901d9fd030, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaggerOfTheWorthy
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::afflict(1)])
    .card();
