// Generated from the card store by `just card header`: notes go below the end marker.
//! Mages' Contest {1}{R}{R}
//! Instant
//!
//! You and target spell's controller bid life. You start the bidding with a bid of 1. In turn
//! order, each player may top the high bid. The bidding ends if the high bid stands. The high
//! bidder loses life equal to the high bid. If you win the bidding, counter that spell.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MagesContest
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::BidLifeBetween {
                bidders: Players::YouAnd(&Players::ControllerOf(Objects::Target(SpecIx::new(0)))),
                opening: 1,
            }),
            Effect::LoseLife {
                player: Players::Chosen,
                amount: Amount::ThatMany,
            },
            if_then(
                Condition::IsPlayer(Players::Chosen, Players::You),
                &counter(target()),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONTEST: &str = Card::MagesContest;
    const BOLT: &str = Card::LightningBolt;
    const LANDS: &[&str] = &[Card::Mountain; 3];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mages' Contest counters the spell when its controller stops bidding")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, LANDS)
            .hand(P1, &[CONTEST])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(CONTEST),
                Resolve,
                ME.chooses_number(0),
                THEM.life(19),
                ME.life(20),
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
        Scenario::new("Mages' Contest leaves the spell of a player who outbids")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, LANDS)
            .hand(P1, &[CONTEST])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.casts(CONTEST),
                Resolve,
                ME.chooses_number(3),
                THEM.chooses_number(0),
                ME.life(17),
                THEM.life(17),
            ]),
        Scenario::new("Mages' Contest on its caster's own spell counters it for one life")
            .interaction(&[BOLT])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[BOLT, CONTEST])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(CONTEST),
                Resolve,
                ME.life(19),
                THEM.life(20),
            ]),
    ];
}
