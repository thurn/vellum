// Generated from the card store by `just card header`: notes go below the end marker.
//! Fog on the Barrow-Downs {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature is a Spirit and can't attack or block. (It loses all other creature types.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::FogOnTheBarrowDowns
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetSubtype(Subtype::Spirit)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();
