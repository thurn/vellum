// Generated from the card store by `just card header`: notes go below the end marker.
//! Drinker of Sorrow {2}{B}
//! Creature — Horror, 5/3
//!
//! This creature can't block.
//! Whenever this creature deals combat damage, sacrifice a permanent.
// End of the generated card header.
// Provisional (unread 52e1f6dbfd47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrinkerOfSorrow
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE).effect(&sacrifice_chosen(
            you(),
            Filter::Any,
            1,
        )),
    ])
    .card();
