// Generated from the card store by `just card header`: notes go below the end marker.
//! Anti-Magic Aura {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be the target of spells and can't be enchanted by other Auras.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AntiMagicAura
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantBeTargetedBySpells {
                objects: Objects::AttachedTo,
                spells: Filter::Any,
            },
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::AttachedTo,
                rule: PermanentRule::CantBeEnchantedByOthers,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
