// Generated from the card store by `just card header`: notes go below the end marker.
//! Flood the Engine {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature or Vehicle
//! When this Aura enters, tap enchanted permanent.
//! Enchanted permanent loses all abilities and doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloodTheEngine
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            creature(),
            Filter::Subtype(Subtype::Vehicle),
        ]))),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
