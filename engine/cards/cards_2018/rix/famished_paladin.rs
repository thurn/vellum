// Generated from the card store by `just card header`: notes go below the end marker.
//! Famished Paladin {1}{W}
//! Creature — Vampire Knight, 3/3
//!
//! This creature doesn't untap during your untap step.
//! Whenever you gain life, untap this creature.
// End of the generated card header.
// Phase draft 69f7549874c5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FamishedPaladin
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&Effect::Untap(this())),
    ])
    .card();
