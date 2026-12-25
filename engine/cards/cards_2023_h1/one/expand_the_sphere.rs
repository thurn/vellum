// Generated from the card store by `just card header`: notes go below the end marker.
//! Expand the Sphere {3}{G}
//! Sorcery
//!
//! Look at the top six cards of your library. Put up to two land cards from among them onto the
//! battlefield tapped and the rest on the bottom of your library in a random order. If you put
//! fewer than two lands onto the battlefield this way, proliferate a number of times equal to the
//! difference. (Choose any number of permanents and/or players, then give each another counter of
//! each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The difference" between two and the lands put onto the battlefield this way.
const DIFFERENCE: Amount = Amount::Difference(&Amount::Fixed(2), &Amount::Count(&those()));

pub static CARD: CardDef = Printed::ExpandTheSphere
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_choose(
            you(),
            6,
            &Choose {
                count: 2,
                up_to: true,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Battlefield { tapped: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&those()),
                Comparison::LessThan,
                Amount::Fixed(2),
            ),
            &do_times(&DIFFERENCE, &Effect::Proliferate),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPHERE: &str = Card::ExpandTheSphere;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Expand the Sphere with no land among the six proliferates twice")
                .hand(P0, &[SPHERE])
                .library(P0, &[BEAR, BEAR, BEAR, BEAR, BEAR, BEAR])
                .player_counters(
                    P1,
                    &[Counters {
                        kind: CounterKind::Poison,
                        count: 1,
                    }],
                )
                .permanents(
                    P0,
                    &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
                )
                .battlefield(
                    P0,
                    &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
                )
                .actions(&[
                    ME.casts(SPHERE),
                    Resolve,
                    ME.answers(DecisionKind::ChooseUpTo, Pick::Card { card: BEAR }),
                    ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                    ME.answers(DecisionKind::ChooseUpTo, Pick::Card { card: BEAR }),
                    ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                    ME.counters(BEAR, CounterKind::PlusOne, 3),
                    THEM.player_counters(CounterKind::Poison, 1),
                ]),
        ];
}
