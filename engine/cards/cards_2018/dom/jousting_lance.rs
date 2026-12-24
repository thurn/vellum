// Generated from the card store by `just card header`: notes go below the end marker.
//! Jousting Lance {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! During your turn, equipped creature has first strike.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 5ab7fb75e131, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoustingLance
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
