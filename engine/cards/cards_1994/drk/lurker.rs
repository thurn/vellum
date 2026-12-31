// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurker {2}{G}
//! Creature — Beast, 2/3
//!
//! This creature can't be the target of spells unless it attacked or blocked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lurker
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantBeTargetedBySpells {
            objects: Objects::This,
            spells: Filter::Any,
        },
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Is(
        this(),
        Filter::AnyOf(&[Filter::AttackedThisTurn, Filter::BlockedThisTurn]),
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
