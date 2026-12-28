// Generated from the card store by `just card header`: notes go below the end marker.
//! Frozen in Ice {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature loses all abilities and can't become untapped.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrozenInIce
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantUntap(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();
