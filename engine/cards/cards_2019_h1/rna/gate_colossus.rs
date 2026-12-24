// Generated from the card store by `just card header`: notes go below the end marker.
//! Gate Colossus {8}
//! Artifact Creature — Construct, 8/8
//!
//! Affinity for Gates (This spell costs {1} less to cast for each Gate you control.)
//! This creature can't be blocked by creatures with power 2 or less.
//! Whenever a Gate you control enters, you may put this card from your graveyard on top of your
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

const TRIGGER_0: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Gate),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GateColossus
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[
                Filter::Subtype(Subtype::Gate),
                Filter::Whose(&Players::You),
            ])),
        ))),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&may(you(), &put_into_library(this(), LibraryPosition::Top))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
