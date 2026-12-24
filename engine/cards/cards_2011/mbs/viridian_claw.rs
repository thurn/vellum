// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Claw {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has first strike.
//! Equip {1}
// End of the generated card header.
// Provisional (unread 154ac2ecd126, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianClaw
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
