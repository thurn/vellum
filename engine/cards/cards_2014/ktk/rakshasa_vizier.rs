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
