// Generated from the card store by `just card header`: notes go below the end marker.
//! Quilled Greatwurm {4}{G}{G}
//! Creature — Wurm, 7/7
//!
//! Trample
//! Whenever a creature you control deals combat damage during your turn, put that many +1/+1
//! counters on it. (It must survive to get the counters.)
//! You may cast this card from your graveyard by removing six counters from among creatures you
//! control in addition to paying its other costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HITS: Trigger = Trigger::deals_in_all(
    vellum_card::Subject::A(Filter::All(&[creature(), yours()])),
    vellum_card::Dealing::Combat,
);

pub static CARD: CardDef = Printed::QuilledGreatwurm
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::remove_any_counters_among(6, creature())],
        enters_with: None,
    }])
    .abilities(&[HITS
        .while_(&Condition::TurnOf(Players::You))
        .effect(&Effect::AddCounters {
            objects: Objects::TriggeredOn,
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        })])
    .card();
