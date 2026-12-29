// Generated from the card store by `just card header`: notes go below the end marker.
//! Kang Prime {3}{U}{B}
//! Legendary Creature — Human Villain, 3/5
//!
//! Flying
//! Whenever Kang Prime enters or attacks, exile cards from the top of your library until you exile
//! a nonland card. Put two time counters on that card. If it doesn't have suspend, it gains
//! suspend. (At the beginning of your upkeep, remove a time counter. When the last is removed, you
//! may cast it without paying its mana cost. If it's a creature, it has haste.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::KangPrime
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS).effect(&Effect::ExileUntil {
            player: you(),
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &sequence(&[
                add_counters(those(), CounterKind::Time, 2),
                Effect::Keyword(&KeywordEffect::GainSuspend(those())),
            ]),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
