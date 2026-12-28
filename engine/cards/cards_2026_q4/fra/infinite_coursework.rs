// Generated from the card store by `just card header`: notes go below the end marker.
//! Infinite Coursework {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature. It becomes unprepared.
//! Enchanted creature loses all abilities and doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfiniteCoursework
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            Effect::SetPrepared {
                objects: Objects::AttachedTo,
                prepared: false,
            },
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();
