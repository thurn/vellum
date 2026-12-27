// Generated from the card store by `just card header`: notes go below the end marker.
//! Warmonger's Chariot {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! As long as equipped creature has defender, it can attack as though it didn't have defender.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarmongersChariot
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&attack_despite_defender(Objects::AttachedTo)).only_if(
            &Condition::Is(Objects::AttachedTo, Filter::Keywords(Keywords::DEFENDER)),
        ),
        Ability::equip(mana("{3}")),
    ])
    .card();
