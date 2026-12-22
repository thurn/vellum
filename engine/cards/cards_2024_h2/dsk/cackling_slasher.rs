// Generated from the card store by `just card header`: notes go below the end marker.
//! Cackling Slasher {3}{B}
//! Creature — Human Assassin, 3/3
//!
//! Deathtouch
//! This creature enters with a +1/+1 counter on it if a creature died this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const A_CREATURE_DIED_THIS_TURN: Condition = Condition::Compare(
    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::CacklingSlasher
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&A_CREATURE_DIED_THIS_TURN)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLASHER: &str = Card::CacklingSlasher;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cackling Slasher enters with a counter after a creature died this turn")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::LightningBolt, SLASHER])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.casts(SLASHER),
                Resolve,
                ME.counters(SLASHER, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Cackling Slasher enters without a counter when no creature died")
            .hand(P0, &[SLASHER])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(SLASHER),
                Resolve,
                ME.counters(SLASHER, CounterKind::PlusOne, 0),
            ]),
    ];
}
