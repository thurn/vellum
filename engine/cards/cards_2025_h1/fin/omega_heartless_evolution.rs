// Generated from the card store by `just card header`: notes go below the end marker.
//! Omega, Heartless Evolution {5}{G}{U}
//! Legendary Artifact Creature — Robot, 8/8
//!
//! Wave Cannon — When Omega enters, for each opponent, tap up to one target nonland permanent that
//! opponent controls. Put X stun counters on each of those permanents and you gain X life, where X
//! is the number of nonbasic lands you control. (If a permanent with a stun counter would become
//! untapped, remove one from it instead.)
// End of the generated card header.

use crate::prelude::*;

/// "The number of nonbasic lands you control".
const NONBASIC_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
    yours(),
])));

pub static CARD: CardDef = Printed::OmegaHeartlessEvolution
    .abilities(&[when_enters(&sequence(&[
        Effect::Tap(target()),
        Effect::AddCounters {
            objects: target(),
            kind: CounterKind::Stun,
            count: NONBASIC_LANDS,
        },
        Effect::GainLife {
            player: Players::You,
            amount: NONBASIC_LANDS,
        },
    ]))
    .target(
        &TargetSpec::permanent(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            Filter::Whose(&Players::EachOpponent),
        ]))
        .for_each_opponent(),
    )])
    .flavor_words(&[FlavorWord::new(0, "Wave Cannon")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
