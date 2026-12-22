// Generated from the card store by `just card header`: notes go below the end marker.
//! Starscape Cleric {1}{B}
//! Creature — Bat Cleric, 2/1
//!
//! Offspring {2}{B} (You may pay an additional {2}{B} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Flying
//! This creature can't block.
//! Whenever you gain life, each opponent loses 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarscapeCleric
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::offspring(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&lose_life(each_opponent(), 1)),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}{B}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
