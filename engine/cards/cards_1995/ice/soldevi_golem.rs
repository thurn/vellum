// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Golem {4}
//! Artifact Creature — Golem, 5/3
//!
//! This creature doesn't untap during your untap step.
//! At the beginning of your upkeep, you may untap target tapped creature an opponent controls. If
//! you do, untap this creature.
// End of the generated card header.
// Phase draft a497bb4db0ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviGolem
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Tapped,
                ]),
            ))
            .effect(&sequence(&[
                may(you(), &Effect::Untap(target())),
                if_then(Condition::Did, &Effect::Untap(this())),
            ])),
    ])
    .card();
