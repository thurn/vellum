// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Scalelord {4}{G}{W}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever one or more +1/+1 counters are put on another creature you control, you may put a +1/+1
//! counter on this creature.
// End of the generated card header.

use crate::prelude::*;

const COUNTERS_ON_ANOTHER: Trigger = Trigger::counters_put(
    Some(CounterKind::PlusOne),
    vellum_card::Subject::Another(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
)
.batched();

pub static CARD: CardDef = Printed::EnduringScalelord
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&COUNTERS_ON_ANOTHER)
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCALELORD: &str = Card::EnduringScalelord;
    const SWIMMER: &str = Card::NimbusSwimmer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature that enters with zero counters does not trigger it")
            .interaction(&[SWIMMER])
            .battlefield(P0, &[SCALELORD, Card::Forest, Card::Island])
            .hand(P0, &[SWIMMER])
            .actions(&[
                ME.casts(SWIMMER),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, SWIMMER, 1),
                ME.pt(SCALELORD, 4, 4),
            ]),
        Scenario::new("a creature that enters with a counter triggers it")
            .interaction(&[SWIMMER])
            .battlefield(P0, &[SCALELORD, Card::Forest, Card::Island, Card::Island])
            .hand(P0, &[SWIMMER])
            .actions(&[
                ME.casts(SWIMMER),
                ME.x(1),
                Resolve,
                stack(1),
                Resolve,
                ME.yes(),
                ME.pt(SCALELORD, 5, 5),
            ]),
    ];
}
