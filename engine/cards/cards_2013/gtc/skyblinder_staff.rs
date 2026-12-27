// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyblinder Staff {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and can't be blocked by creatures with flying.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyblinderStaff
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
        ))
        .in_paragraph_before(),
        Ability::equip(mana("{3}")),
    ])
    .card();
