// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambassador K'Ehleyr {2}{W}
//! Legendary Creature — Klingon Human Advisor, 2/2
//!
//! Vigilance
//! Parley — At the beginning of combat on your turn, each player reveals the top card of their
//! library, then draws a card. For each nonland card revealed this way, put a +1/+1 counter on
//! Ambassador K'Ehleyr.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Counted before the draw: a card that has been drawn is a new object.
const NONLAND_REVEALED: Objects =
    Objects::Matching(&Objects::Those, Filter::Not(&Filter::Types(Types::LAND)));

pub static CARD: CardDef = Printed::AmbassadorKehleyr
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                reveal(top_of_library(&Players::EachPlayer, 1)),
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Count(&NONLAND_REVEALED),
                },
                draw(Players::EachPlayer, 1),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ambassador K'Ehleyr gets a counter for each nonland card revealed")
                .battlefield(P0, &[Card::AmbassadorKehleyr])
                .library(P0, &[Prop::Vanilla, Card::Island])
                .library(P1, &[Card::Island, Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    Resolve,
                    ME.counters(Card::AmbassadorKehleyr, CounterKind::PlusOne, 1),
                    ME.has(Zone::Hand, Prop::Vanilla, 1),
                    THEM.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
