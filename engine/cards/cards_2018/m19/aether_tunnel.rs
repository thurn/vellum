// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Tunnel {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 and can't be blocked.
// End of the generated card header.
// Provisional (unread cf01d47afa83, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherTunnel
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
