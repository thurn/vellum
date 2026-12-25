// Generated from the card store by `just card header`: notes go below the end marker.
//! Isshin, Two Heavens as One {R}{W}{B}
//! Legendary Creature — Human Samurai, 3/4
//!
//! If a creature attacking causes a triggered ability of a permanent you control to trigger, that
//! ability triggers an additional time.
// End of the generated card header.
// Provisional (unread 6f3536f65209, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsshinTwoHeavensAsOne
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
            cause: TriggerCause::CreatureAttacking,
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])
    .card();
