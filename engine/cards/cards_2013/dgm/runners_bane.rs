// Generated from the card store by `just card header`: notes go below the end marker.
//! Runner's Bane {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature with power 3 or less
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunnersBane
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_most(3),
        ]))),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
