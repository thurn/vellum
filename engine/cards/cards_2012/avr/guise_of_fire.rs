// Generated from the card store by `just card header`: notes go below the end marker.
//! Guise of Fire {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/-1 and attacks each combat if able.
// End of the generated card header.
// Provisional (unread c9cde90f98cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuiseOfFire
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, -1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
