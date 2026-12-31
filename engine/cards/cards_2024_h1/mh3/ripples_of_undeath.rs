// Generated from the card store by `just card header`: notes go below the end marker.
//! Ripples of Undeath {1}{B}
//! Enchantment
//!
//! At the beginning of your first main phase, mill three cards. Then you may pay {1} and 3 life. If
//! you do, put a card from among those cards into your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RipplesOfUndeath
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                mill(you(), 3),
                may_pay_cost(you(), Cost::of(mana("{1}"), &[CostPart::Life(3)])),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        choose(you(), Objects::Milled, Prompt::new(Purpose::Choose).most(1)),
                        return_to_hand(those()),
                    ]),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Paying for Ripples of Undeath puts a milled card into hand")
                .interaction(&[Card::Savannah, Card::Taiga])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::RipplesOfUndeath, Card::Plains])
                .library(
                    P0,
                    &[
                        Card::Savannah,
                        Card::Taiga,
                        Card::Taiga,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::Savannah),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Taiga),
                        count: 2,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some(Card::Savannah),
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Plains,
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Plains,
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 17,
                    }),
                ]),
        ];
}
