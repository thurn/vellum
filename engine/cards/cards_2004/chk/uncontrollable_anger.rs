// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncontrollable Anger {2}{R}{R}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature
//! Enchanted creature gets +2/+2 and attacks each combat if able.
// End of the generated card header.
// Provisional (unread 001a912aa6ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncontrollableAnger
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
