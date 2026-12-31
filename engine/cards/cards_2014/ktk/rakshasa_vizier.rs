// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakshasa Vizier {2}{B}{G}{U}
//! Creature — Demon, 4/4
//!
//! Whenever one or more cards are put into exile from your graveyard, put that many +1/+1 counters
//! on this creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakshasaVizier
    .abilities(&[Ability::triggered(
        &Trigger::put_into_exile(ZoneSet::GRAVEYARD, Filter::Any).whose(Players::You),
    )
    .effect(&Effect::AddCounters {
        objects: this(),
        kind: CounterKind::PlusOne,
        count: Amount::Carried,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Rakshasa Vizier gets a counter for each card Bojuka Bog exiles from your graveyard",
    )
    .interaction(&[Card::BojukaBog])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::RakshasaVizier])
    .hand(P0, &[Card::BojukaBog])
    .graveyard(P0, &[Card::GrizzlyBears, Card::GrizzlyBears, Card::Forest])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::PlayLand {
            player: P0,
            card: Card::BojukaBog,
        },
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: None,
            count: 3,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::RakshasaVizier,
            kind: CounterKind::PlusOne,
            count: 3,
        }),
    ])];
}
