// Generated from the card store by `just card header`: notes go below the end marker.
//! Iona's Blessing {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2, has vigilance, and can block an additional creature each combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IonasBlessing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::AttachedTo, 1),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
