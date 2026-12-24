// Generated from the card store by `just card header`: notes go below the end marker.
//! Labyrinth Adversary {3}{R}
//! Creature — Minotaur, 4/3
//!
//! Trample (This creature can deal excess combat damage to the player it's attacking.)
//! Whenever you attack, you may pay {1}{R}. When you do, target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 8b1e15f69b1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LabyrinthAdversary
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}{R}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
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
