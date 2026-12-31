// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloatfly Swarm {3}{B}
//! Creature — Insect Mutant, 0/0
//!
//! Flying
//! This creature enters with five +1/+1 counters on it.
//! If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
//! damage, remove that many +1/+1 counters from it, then give each player a rad counter for each
//! +1/+1 counter removed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloatflySwarm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::replacing(&Replacement::prevents_damage_giving_each_player(
            CounterKind::PlusOne,
            CounterKind::Rad,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Lightning Bolt on Bloatfly Swarm gives each player rad counters")
                .interaction(&[Card::Badlands, Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Badlands,
                        Card::Badlands,
                        Card::Badlands,
                        Card::Badlands,
                        Card::Badlands,
                        Card::Badlands,
                    ],
                )
                .hand(P0, &[Card::BloatflySwarm, Card::LightningBolt])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::BloatflySwarm),
                    Action::pass(P0),
                    Action::cast(P0, Card::LightningBolt),
                    Action::choose(P0, DecisionKind::Target, Card::BloatflySwarm),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::BloatflySwarm,
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::PlayerCounters {
                        player: P0,
                        kind: CounterKind::Rad,
                        count: 3,
                    }),
                    Action::assert(Assertion::PlayerCounters {
                        player: P1,
                        kind: CounterKind::Rad,
                        count: 3,
                    }),
                ]),
        ];
}
