// Generated from the card store by `just card header`: notes go below the end marker.
//! Imodane, the Pyrohammer {2}{R}{R}
//! Legendary Creature — Human Knight, 4/4
//!
//! Whenever an instant or sorcery spell you control that targets only a single creature deals
//! damage to that creature, Imodane deals that much damage to each opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImodaneThePyrohammer
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        vellum_card::Subject::A(Filter::All(&[instant_or_sorcery(), yours()])),
        vellum_card::Dealing::Any,
        vellum_card::DealtTo::SoleTarget(&creature()),
    ))
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Carried,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Imodane repeats only the damage Flames deals to its target")
                .interaction(&[Card::FlamesOfTheRazeBoar])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::ImodaneThePyrohammer,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::FlamesOfTheRazeBoar])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[
                        "Grizzly Bears",
                        "Silvercoat Lion",
                        "Silvercoat Lion",
                        "Silvercoat Lion",
                        "Silvercoat Lion",
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::FlamesOfTheRazeBoar),
                    Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 16,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Grizzly Bears",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Silvercoat Lion",
                        count: 0,
                    }),
                ]),
        ];
}
