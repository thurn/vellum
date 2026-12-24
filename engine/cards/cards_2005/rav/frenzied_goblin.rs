// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Goblin {R}
//! Creature — Goblin Berserker, 1/1
//!
//! Whenever this creature attacks, you may pay {R}. If you do, target creature can't block this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedGoblin
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may_pay(you(), mana("{R}")),
            if_then(
                if_you_do(),
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
