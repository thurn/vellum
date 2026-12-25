// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos, Patron of Chaos {4}{B}{R}
//! Legendary Creature — Demon, 6/6
//!
//! Flying, trample
//! At the beginning of your end step, target opponent may sacrifice two nonland, nontoken
//! permanents of their choice. If they don't, you draw two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

/// "Sacrifice two nonland, nontoken permanents of their choice."
const TWO_PERMANENTS: Cost = Cost::of_parts(&[CostPart::Chosen(
    CostAction::Sacrifice,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[nonland(), Filter::Not(&Filter::Token)]),
        other: false,
        measure: Measure::Count(2),
    },
)]);

pub static CARD: CardDef = Printed::RakdosPatronOfChaos
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may_pay_cost(target_player(), TWO_PERMANENTS),
                if_then(Condition::Not(&Condition::Did), &draw(you(), 2)),
            ])),
    ])
    .card();
