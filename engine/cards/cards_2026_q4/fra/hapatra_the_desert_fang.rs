// Generated from the card store by `just card header`: notes go below the end marker.
//! Hapatra, the Desert Fang {2}{B}{B}{G}
//! Legendary Creature — Human Cleric, 3/3
//!
//! When Hapatra enters, for each opponent, put X -1/-1 counters on up to one target creature that
//! player controls, where X is the greatest mana value among cards in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HapatraTheDesertFang
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .for_each_opponent(),
        )
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::MinusOne,
            count: Amount::Greatest(
                Stat::ManaValue,
                &cards_in(Zone::Graveyard, &Players::You, Filter::Any),
            ),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
