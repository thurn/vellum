// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Sovereign {4}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying, trample
//! Skip your draw step.
//! Whenever you play a land or cast a spell, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalSovereign
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: you(),
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(&const { Trigger::plays_from(Players::You, ZoneSet::ALL) })
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();
