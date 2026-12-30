// Generated from the card store by `just card header`: notes go below the end marker.
//! Lathiel, the Bounteous Dawn {2}{G}{W}
//! Legendary Creature — Unicorn, 2/2
//!
//! Lifelink
//! At the beginning of each end step, if you gained life this turn, distribute up to that many
//! +1/+1 counters among any number of other target creatures.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

const LIFE_GAINED: Amount = Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn);

pub static CARD: CardDef = Printed::LathielTheBounteousDawn
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::GainedLifeThisTurn(Players::You))
            .target(&TargetSpec::permanent(creature()).other().range(0, u8::MAX))
            .effect(&Effect::AddCounters {
                objects: Objects::Target(SpecIx::new(0)),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::UpTo(&LIFE_GAINED),
                },
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
