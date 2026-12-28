// Generated from the card store by `just card header`: notes go below the end marker.
//! Chekov and McCoy {3}{G}{U}
//! Legendary Creature — Human Pilot Doctor, 3/3
//!
//! Whenever you put one or more +1/+1 counters on Chekov and McCoy, you may draw that many cards.
//! Do this only once each turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChekovAndMccoy
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                .whose(Players::You)
                .batched()
        },
    )
    .effect(&may(
        you(),
        &Effect::Draw {
            player: you(),
            count: Amount::Carried,
        },
    ))
    .do_only_once_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Chekov and McCoy draw a card for a counter")
            .hand(P0, &["Battlegrowth"])
            .battlefield(P0, &[Card::ChekovAndMccoy, Card::Forest])
            .library(P0, &[Card::Island, Card::Island])
            .interaction(&["Battlegrowth"])
            .actions(&[
                ME.casts("Battlegrowth"),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, Card::Island, 1),
            ])];
}
