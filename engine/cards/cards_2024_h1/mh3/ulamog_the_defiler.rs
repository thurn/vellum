// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog, the Defiler {10}
//! Legendary Creature — Eldrazi, 7/7
//!
//! When you cast this spell, target opponent exiles the top half of their library, rounded up.
//! Ward—Sacrifice two permanents.
//! Ulamog enters with a number of +1/+1 counters on it equal to the greatest mana value among cards
//! in exile.
//! Ulamog has annihilator X, where X is the number of +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEM: Players = nth_target_player(0);

/// "Half their library, rounded up".
const HALF_THEIR_LIBRARY: Amount = Amount::Half {
    of: &Amount::Count(&library_of(&THEM)),
    round_up: true,
};

/// "The greatest mana value among cards in exile": a token there is no card.
static GREATEST_IN_EXILE: Amount = Amount::Greatest(
    Stat::ManaValue,
    &Objects::All {
        zone: Zone::Exile,
        filter: nontoken(),
    },
);

/// "Defending player sacrifices X permanents", where X is the number of +1/+1 counters on
/// Ulamog.
static SACRIFICE_X: Effect = Effect::SacrificeChosen {
    player: Players::DefendingPlayer,
    filter: Filter::Any,
    count: Amount::Counters(Objects::This, CounterKind::PlusOne),
    distinct_types: Types::NONE,
    other: false,
};

pub static CARD: CardDef = Printed::UlamogTheDefiler
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::opponent())
            .effect(&exile(top_of_library_amount(&THEM, &HALF_THEIR_LIBRARY))),
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice_n(Filter::Any, 2)])),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &GREATEST_IN_EXILE,
        )),
        Ability::annihilator_x(&SACRIFICE_X),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ulamog's annihilator counts a counter Luminarch Aspirant adds")
                .interaction(&[
                    Card::LuminarchAspirant,
                    Card::EliteVanguard,
                    Card::GrizzlyBears,
                    Card::Taiga,
                ])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::LuminarchAspirant,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::UlamogTheDefiler])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .library(
                    P1,
                    &[
                        Card::EliteVanguard,
                        Card::GrizzlyBears,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Taiga,
                    ],
                )
                .actions(&[
                    Action::cast(P0, Card::UlamogTheDefiler),
                    Action::choose(P0, DecisionKind::Target, Card::UlamogTheDefiler),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Target, Card::UlamogTheDefiler),
                    Action::choose(P0, DecisionKind::Attacker, Card::UlamogTheDefiler),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: None,
                        count: 7,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 9,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::Mountain),
                        count: 4,
                    }),
                ]),
        ];
}
