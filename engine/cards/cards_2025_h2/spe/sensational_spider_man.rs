// Generated from the card store by `just card header`: notes go below the end marker.
//! Sensational Spider-Man {1}{W}{U}
//! Legendary Creature — Spider Human Hero, 3/3
//!
//! Whenever Sensational Spider-Man attacks, tap target creature defending player controls and put a
//! stun counter on it. Then you may remove up to three stun counters from among all permanents.
//! Draw cards equal to the number of stun counters removed this way.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SensationalSpiderMan
    .abilities(&[whenever_attacks(&sequence(&[
        Effect::Tap(target()),
        add_counters(target(), CounterKind::Stun, 1),
        Effect::Choice(ChoiceEffect::Counters(CounterChoice::RemoveUpToAmong {
            among: permanents(Filter::Any),
            kind: CounterKind::Stun,
            max: 3,
        })),
        Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    ]))
    .target(&TargetSpec::permanent(Filter::All(&[
        creature(),
        Filter::Whose(&Players::DefendingPlayer),
    ])))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
