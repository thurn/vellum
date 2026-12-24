// Generated from the card store by `just card header`: notes go below the end marker.
//! Famished Paladin {1}{W}
//! Creature — Vampire Knight, 3/3
//!
//! This creature doesn't untap during your untap step.
//! Whenever you gain life, untap this creature.
// End of the generated card header.
// Provisional (unread 69f7549874c5, rulings, ui): `just set debt` says what is left to settle.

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
