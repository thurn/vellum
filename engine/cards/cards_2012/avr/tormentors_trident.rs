// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormentor's Trident {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0 and attacks each combat if able.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 4c0540fc2ac7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TormentorsTrident
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::equip(mana("{3}")),
    ])
    .card();
