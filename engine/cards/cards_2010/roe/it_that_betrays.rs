// Generated from the card store by `just card header`: notes go below the end marker.
//! It That Betrays {12}
//! Creature — Eldrazi, 11/11
//!
//! Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of
//! their choice.)
//! Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under
//! your control.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutOnto, Subject};

pub static CARD: CardDef = Printed::ItThatBetrays
    .abilities(&[
        Ability::annihilator(2),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::EachOpponent,
                    Subject::A(Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Token),
                    ])),
                )
            },
        )
        .effect(&put_onto_battlefield(&PutOnto {
            under: Some(you()),
            ..onto_battlefield(Objects::TriggeredOnIn(Zone::Graveyard))
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BETRAYER: &str = Card::ItThatBetrays;

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent steals P0's artifact, then annihilator makes them sacrifice it and a
        // creature of their own. Each comes back under P0's control.
        Scenario::new("It That Betrays takes a permanent its controller owns and one it took")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Prop::Thief])
            .battlefield(P0, &[BETRAYER, Prop::Artifact])
            .battlefield(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                Action::Cast {
                    player: P1,
                    card: Prop::Thief,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                THEM.x(1),
                Resolve,
                Resolve,
                THEM.controls(Prop::Artifact, 1),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BETRAYER),
                Resolve,
                THEM.picks(Prop::Artifact),
                THEM.picks(Prop::Vanilla),
                Action::order_trigger(P0, BETRAYER, 1),
                ME.has(Zone::Graveyard, Prop::Artifact, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                stack(2),
                Resolve,
                Resolve,
                ME.controls(Prop::Artifact, 1),
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Artifact, 0),
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
