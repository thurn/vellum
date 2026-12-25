// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Bracers {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature gets +1/+1 and can't be blocked except by creatures with flying.
// End of the generated card header.
// Provisional (unread 61c80accc6b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopBracers
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING)),
        ))
        .in_paragraph_before(),
    ])
    .card();
