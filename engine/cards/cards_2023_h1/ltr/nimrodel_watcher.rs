// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimrodel Watcher {1}{U}
//! Creature — Elf Scout, 2/1
//!
//! Whenever you scry, this creature gets +1/+0 until end of turn and can't be blocked this turn.
//! This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 387057858fb7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimrodelWatcher
    .abilities(&[Ability::triggered(&Trigger::scries(Players::You))
        .triggers_once_each_turn()
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
