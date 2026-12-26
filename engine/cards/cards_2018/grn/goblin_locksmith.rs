// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Locksmith {1}{R}
//! Creature — Goblin Rogue, 2/1
//!
//! Whenever this creature attacks, creatures with defender can't block this turn.
// End of the generated card header.
// Provisional (unread 020631715f69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinLocksmith
    .abilities(&[whenever_attacks(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::DEFENDER),
            ]))),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
