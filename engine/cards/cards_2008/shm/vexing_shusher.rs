// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Shusher {R/G}{R/G}
//! Creature — Goblin Shaman, 2/2
//!
//! This spell can't be countered.
//! {R/G}: Target spell can't be countered.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::VexingShusher
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{R/G}")))
            .target(&TargetSpec::spell())
            .effect(&Effect::Keyword(&KeywordEffect::CantBeCountered(target()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
