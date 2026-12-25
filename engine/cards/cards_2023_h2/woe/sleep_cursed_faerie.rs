// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleep-Cursed Faerie {U}
//! Creature — Faerie Wizard, 3/3
//!
//! Flying, ward {2}
//! This creature enters tapped with three stun counters on it. (If it would become untapped, remove
//! a stun counter from it instead.)
//! {1}{U}: Untap this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS: [Ability; 2] = enters_tapped_with_counters(&Replacement::enters_with_counters(
    CounterKind::Stun,
    &Amount::Fixed(3),
));

pub static CARD: CardDef = Printed::SleepCursedFaerie
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        ENTERS[0],
        ENTERS[1],
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&Effect::Untap(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
