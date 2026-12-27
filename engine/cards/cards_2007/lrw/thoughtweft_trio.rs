// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtweft Trio {2}{W}{W}
//! Creature — Kithkin Soldier, 5/5
//!
//! First strike, vigilance
//! Champion a Kithkin (When this enters, sacrifice it unless you exile another Kithkin you control.
//! When this leaves the battlefield, that card returns to the battlefield.)
//! This creature can block any number of creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtweftTrio
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::Subtype(Subtype::Kithkin),
        })),
        Ability::champion_return(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAnyNumber(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
