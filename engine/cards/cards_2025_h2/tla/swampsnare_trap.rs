// Generated from the card store by `just card header`: notes go below the end marker.
//! Swampsnare Trap {2}{B}
//! Enchantment — Aura
//!
//! This spell costs {1} less to cast if it targets a creature with flying.
//! Enchant creature
//! Enchanted creature gets -5/-3.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "It targets a creature with flying."
const TARGETS_A_FLIER: Filter = Filter::Targets {
    what: &Recipients::Permanents(permanents(Filter::All(&[
        creature(),
        Filter::Keywords(Keywords::FLYING),
    ]))),
    only: false,
};

pub static CARD: CardDef = Printed::SwampsnareTrap
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            TARGETS_A_FLIER,
            SpellCost::Less(1),
        ))
        .on_the_stack(),
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-5, -3)],
        }),
    ])
    .card();
