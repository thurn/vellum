// Generated from the card store by `just card header`: notes go below the end marker.
//! Capital Punishment {4}{B}{B}
//! Sorcery
//!
//! Council's dilemma — Starting with you, each player votes for death or taxes. Each opponent
//! sacrifices a creature of their choice for each death vote and discards a card for each taxes
//! vote.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapitalPunishment
    .abilities(&[Ability::spell().effect(&Effect::vote(
        &["death", "taxes"],
        &sequence(&[
            Effect::SacrificeChosen {
                player: each_opponent(),
                filter: creature(),
                count: Amount::Votes(0),
                distinct_types: Types::NONE,
                other: false,
            },
            Effect::Discard {
                player: each_opponent(),
                count: Amount::Votes(1),
            },
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PUNISHMENT: &str = Card::CapitalPunishment;
    const ORCHARD: &str = Card::OrchardElemental;
    const ILLUSION: &str = Card::IllusionOfChoice;
    const DEATH: u8 = 0;
    const TAXES: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each opponent sacrifices twice before anyone discards")
            .seats(3)
            .hand(P0, &[PUNISHMENT])
            .battlefield(P0, &[Card::Swamp; 6])
            .battlefield(
                P1,
                &[Card::GrizzlyBears, Card::HillGiant, Card::SavannahLions],
            )
            .battlefield(
                P2,
                &[Card::GrizzlyBears, Card::HillGiant, Card::SavannahLions],
            )
            .hand(P1, &[Card::Mountain, Card::Forest])
            .hand(P2, &[Card::Island, Card::Plains])
            .actions(&[
                ME.casts(PUNISHMENT),
                Resolve,
                ME.chooses_number(DEATH),
                Player(P1).chooses_number(DEATH),
                Player(P2).chooses_number(TAXES),
                Player(P1).chooses(DecisionKind::ChooseObject, Card::GrizzlyBears),
                Player(P1).chooses(DecisionKind::ChooseObject, Card::HillGiant),
                Player(P2).chooses(DecisionKind::ChooseObject, Card::HillGiant),
                Player(P2).chooses(DecisionKind::ChooseObject, Card::SavannahLions),
                Player(P1).chooses(DecisionKind::ChooseObject, Card::Mountain),
                Player(P2).chooses(DecisionKind::ChooseObject, Card::Island),
                Player(P1).has(Zone::Battlefield, Card::SavannahLions, 1),
                Player(P2).has(Zone::Battlefield, Card::GrizzlyBears, 1),
                Player(P1).has(Zone::Hand, Card::Forest, 1),
                Player(P2).has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("One player chooses each vote for both spells and abilities")
            .interaction(&[ILLUSION, ORCHARD])
            .hand(P0, &[ILLUSION, ORCHARD, PUNISHMENT])
            .library(P0, &[Card::Island])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears, Card::HillGiant])
            .hand(P1, &[Card::Mountain, Card::Forest])
            .actions(&[
                ME.casts(ILLUSION),
                Resolve,
                ME.casts(ORCHARD),
                Resolve,
                Resolve,
                ME.chooses_number(0),
                ME.chooses_number(1),
                ME.life(23),
                ME.casts(PUNISHMENT),
                Resolve,
                ME.chooses_number(DEATH),
                ME.chooses_number(TAXES),
                THEM.chooses(DecisionKind::ChooseObject, Card::HillGiant),
                THEM.chooses(DecisionKind::ChooseObject, Card::Mountain),
                THEM.has(Zone::Battlefield, Card::GrizzlyBears, 1),
                THEM.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
