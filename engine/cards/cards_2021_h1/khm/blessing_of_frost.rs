// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessing of Frost {3}{G}
//! Snow Sorcery
//!
//! Distribute X +1/+1 counters among any number of creatures you control, where X is the amount of
//! {S} spent to cast this spell. Then draw a card for each creature you control with power 4 or
//! greater.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessingOfFrost
    .abilities(&[Ability::spell().effect(&sequence(&[
        distribute_among_by(
            permanents(creature_you_control()),
            CounterKind::PlusOne,
            Amount::Paid(PaidAmount::SnowManaSpent),
        ),
        Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                creature_you_control(),
                power_at_least(4),
            ]))),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLESSING: &str = Card::BlessingOfFrost;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A creature that reaches power 4 from the counters draws a card")
                .hand(P0, &[BLESSING])
                .battlefield(
                    P0,
                    &[
                        Card::SnowCoveredForest,
                        Card::SnowCoveredForest,
                        Card::SnowCoveredForest,
                        Card::Forest,
                        Prop::GreenCreature,
                    ],
                )
                .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
                .actions(&[
                    ME.casts(BLESSING),
                    Resolve,
                    ME.yes(),
                    ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 3),
                    ME.has(Zone::Hand, Card::Forest, 1),
                ]),
        ];
}
