// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Battle Jester {3}{R}
//! Creature — Goblin, 2/2
//!
//! Whenever you cast a red spell, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 979ee427d718, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBattleJester
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
