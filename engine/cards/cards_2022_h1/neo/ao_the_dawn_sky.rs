// Generated from the card store by `just card header`: notes go below the end marker.
//! Ao, the Dawn Sky {3}{W}{W}
//! Legendary Creature — Dragon Spirit, 5/4
//!
//! Flying, vigilance
//! When Ao dies, choose one —
//! • Look at the top seven cards of your library. Put any number of nonland permanent cards with
//! total mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of
//! your library in a random order.
//! • Put two +1/+1 counters on each permanent you control that's a creature or Vehicle.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND_PERMANENT: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::Not(&Filter::Types(Types::LAND)),
]);

static TAKEN: ChooseTotal = ChooseTotal {
    filter: NONLAND_PERMANENT,
    to: PutTo::Battlefield { tapped: false },
    stat: Stat::ManaValue,
    total: 4,
};

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &dig_choose_total(you(), 7, &TAKEN, LibraryRest::Bottom(LibraryOrder::Random)),
        &[],
    ),
    Mode::new(
        &add_counters(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
            ])),
            CounterKind::PlusOne,
            2,
        ),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::AoTheDawnSky
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::DIES).choosing(&MODAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "An Aura Ao picks with nothing to enchant goes to the bottom with the rest",
    )
    .interaction(&[Card::WrathOfGod, Card::AncestralRecall, Card::Rancor])
    .hand(P0, &[Card::WrathOfGod, Card::AncestralRecall])
    .battlefield(
        P0,
        &[
            Card::AoTheDawnSky,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Island,
        ],
    )
    .library(
        P0,
        &[
            Card::Rancor,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .actions(&[
        ME.casts(Card::WrathOfGod),
        Resolve,
        ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
        Resolve,
        ME.picks_up_to(Card::Rancor),
        ME.casts(Card::AncestralRecall),
        ME.targets_player(ME),
        Resolve,
        ME.has(Zone::Hand, Card::Island, 3),
    ])];
}
