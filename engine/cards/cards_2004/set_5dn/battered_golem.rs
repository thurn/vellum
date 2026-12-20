// Generated from the card store by `just card header`: notes go below the end marker.
//! Battered Golem {3}
//! Artifact Creature — Golem, 3/2
//!
//! This creature doesn't untap during your untap step.
//! Whenever an artifact enters, you may untap this creature.
// End of the generated card header.
// Phase draft 1a5cf91a45b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatteredGolem
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
