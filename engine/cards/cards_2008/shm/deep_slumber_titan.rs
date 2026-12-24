// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep-Slumber Titan {2}{R}{R}
//! Creature — Giant Warrior, 7/7
//!
//! This creature enters tapped.
//! This creature doesn't untap during your untap step.
//! Whenever this creature is dealt damage, untap it.
// End of the generated card header.
// Provisional (unread 2dc151802dfa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepSlumberTitan
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::Untap(this())),
    ])
    .card();
