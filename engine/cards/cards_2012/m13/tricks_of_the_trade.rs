// Generated from the card store by `just card header`: notes go below the end marker.
//! Tricks of the Trade {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0 and can't be blocked.
// End of the generated card header.
// Provisional (unread 98902e51fb28, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TricksOfTheTrade
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
