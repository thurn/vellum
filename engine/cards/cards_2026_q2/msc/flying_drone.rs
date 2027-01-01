// Generated from the card store by `just card header`: notes go below the end marker.
//! Flying Drone {1}{U}
//! Artifact Creature — Robot Scout, 1/2
//!
//! Flying, vigilance
//! {1}{U}, {T}: Draw a card, then discard a card. This ability costs {1}{U} less to activate if
//! another creature with flying entered the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FLIER: Filter = Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]);

const ANOTHER_FLIER_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &FLIER,
    another: true,
};

pub static CARD: CardDef = Printed::FlyingDrone
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
            .costs_less_mana_if(&ActivationReduction {
                mana: mana("{1}{U}"),
                condition: ANOTHER_FLIER_ENTERED,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Flying Drone entering does not make its own spells cheaper")
                .interaction(&[Card::Fervor, Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Fervor,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::FlyingDrone])
                .library(P0, &[Card::LightningBolt])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::FlyingDrone),
                    Action::activate(P0, Card::FlyingDrone, 0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::Island,
                        count: 4,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P1,
                        card: Card::Island,
                        count: 0,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::FlyingDrone,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 1,
                    }),
                ]),
        ];
}
