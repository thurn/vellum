// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhoira, Weatherlight Captain {2}{U}{R}
//! Legendary Creature — Human Artificer, 3/3
//!
//! Whenever you cast a historic spell, draw a card. (Artifacts, legendaries, and Sagas are
//! historic.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JhoiraWeatherlightCaptain
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic)).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JHOIRA: &str = Card::JhoiraWeatherlightCaptain;
    const OPAL: &str = Card::MoxOpal;

    // Ruling: "Having two of those qualities doesn't make a spell more historic than another or
    // provide an additional bonus". The card is drawn before the spell resolves.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A legendary artifact is historic once")
            .interaction(&[OPAL])
            .battlefield(P0, &[JHOIRA])
            .hand(P0, &[OPAL])
            .library(P0, &[Card::Island, Card::Plains, Card::Swamp])
            .actions(&[
                ME.casts(OPAL),
                stack(2),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Hand, Card::Plains, 0),
                ME.controls(OPAL, 0),
                Resolve,
                ME.controls(OPAL, 1),
                ME.has(Zone::Hand, Card::Plains, 0),
            ]),
        Scenario::new("Jhoira draws for an artifact spell, Ornithopter")
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::JhoiraWeatherlightCaptain])
            .hand(P0, &[Card::Ornithopter])
            .library(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Ornithopter),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];
}
