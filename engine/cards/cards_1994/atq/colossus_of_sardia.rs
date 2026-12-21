// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossus of Sardia {9}
//! Artifact Creature — Golem, 9/9
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! This creature doesn't untap during your untap step.
//! {9}: Untap this creature. Activate only during your upkeep.
// End of the generated card header.
// Phase draft ae2b02e1b30b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossusOfSardia
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{9}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .effect(&Effect::Untap(this())),
    ])
    .card();
