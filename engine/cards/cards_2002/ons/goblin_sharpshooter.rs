// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Sharpshooter {2}{R}
//! Creature — Goblin, 1/1
//!
//! This creature doesn't untap during your untap step.
//! Whenever a creature dies, untap this creature.
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft a826a6201efc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinSharpshooter
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&Effect::Untap(this())),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
