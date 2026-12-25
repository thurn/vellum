// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorrac Battlehorns {2}
//! Artifact — Equipment
//!
//! Equipped creature has trample and can't be blocked by more than one creature.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread ad23c845af8d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VorracBattlehorns
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::rule_change(&blocked_by(Objects::AttachedTo, BlockedBy::AtMost(1)))
            .in_paragraph_before(),
        Ability::equip(mana("{1}")),
    ])
    .card();
