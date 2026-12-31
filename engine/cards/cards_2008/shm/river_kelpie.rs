// Generated from the card store by `just card header`: notes go below the end marker.
//! River Kelpie {3}{U}{U}
//! Creature — Beast, 3/3
//!
//! Whenever this creature or another permanent enters from a graveyard, draw a card.
//! Whenever a player casts a spell from a graveyard, draw a card.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverKelpie
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::EntersFrom(Zone::Graveyard),
                    vellum_card::Subject::ThisOr(Filter::Any),
                )
            },
        )
        .effect(&draw(you(), 1)),
        Ability::triggered(
            &const { Trigger::casts_from(Players::EachPlayer, Filter::Any, Zone::Graveyard) },
        )
        .effect(&draw(you(), 1)),
        Ability::persist(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("River Kelpie draws when Reanimate returns a creature from a graveyard")
                .interaction(&[Card::Reanimate])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(P0, &[Card::RiverKelpie, Card::Swamp])
                .hand(P0, &[Card::Reanimate])
                .graveyard(P0, &[Card::GrizzlyBears])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::Reanimate),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::GrizzlyBears,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 1,
                    }),
                ]),
        ];
}
