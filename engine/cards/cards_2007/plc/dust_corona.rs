// Generated from the card store by `just card header`: notes go below the end marker.
//! Dust Corona {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0 and can't be blocked by creatures with flying.
// End of the generated card header.
// Provisional (unread 050817b9261c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DustCorona
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
        ))
        .in_paragraph_before(),
    ])
    .card();
