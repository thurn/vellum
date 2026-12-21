// Generated from the card store by `just card header`: notes go below the end marker.
//! Elaborate Firecannon {2}
//! Artifact
//!
//! This artifact doesn't untap during your untap step.
//! {4}, {T}: This artifact deals 2 damage to any target.
//! At the beginning of your upkeep, you may discard a card. If you do, untap this artifact.
// End of the generated card header.
// Phase draft a4d5ee1b9bbe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElaborateFirecannon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &Effect::Untap(this())),
        ])),
    ])
    .card();
