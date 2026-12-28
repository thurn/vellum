// Generated from the card store by `just card header`: notes go below the end marker.
//! Plumes of Peace {1}{W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
//! Forecast — {W}{U}, Reveal this card from your hand: Tap target creature. (Activate only during
//! your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlumesOfPeace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::forecast(
            mana("{W}{U}"),
            &TargetSpec::creature(),
            &Effect::Tap(target()),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
