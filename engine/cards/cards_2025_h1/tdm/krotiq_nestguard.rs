// Generated from the card store by `just card header`: notes go below the end marker.
//! Krotiq Nestguard {2}{G}
//! Creature — Insect, 4/4
//!
//! Defender
//! {2}{G}: This creature can attack this turn as though it didn't have defender.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrotiqNestguard
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
