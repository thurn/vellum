// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Juggernaut {4}
//! Artifact Creature — Juggernaut, 5/5
//!
//! This creature attacks each combat if able.
//! This creature doesn't untap during your untap step.
//! Whenever another creature dies, untap this creature.
// End of the generated card header.
// Phase draft 338557f95964: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicJuggernaut
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&Effect::Untap(this())),
    ])
    .card();
