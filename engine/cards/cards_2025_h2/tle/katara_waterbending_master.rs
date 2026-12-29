// Generated from the card store by `just card header`: notes go below the end marker.
//! Katara, Waterbending Master {1}{U}
//! Legendary Creature — Human Warrior Ally, 1/3
//!
//! Whenever you cast a spell during an opponent's turn, you get an experience counter.
//! Whenever Katara attacks, you may draw a card for each experience counter you have. If you do,
//! discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KataraWaterbendingMaster
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::EachOpponent))
            .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        whenever_attacks(&sequence(&[
            may(
                you(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::PlayerCounters(Players::You, CounterKind::Experience),
                },
            ),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
