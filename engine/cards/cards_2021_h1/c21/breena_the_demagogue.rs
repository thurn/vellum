// Generated from the card store by `just card header`: notes go below the end marker.
//! Breena, the Demagogue {1}{W}{B}
//! Legendary Creature — Bird Warlock, 1/3
//!
//! Flying
//! Whenever a player attacks one of your opponents, if that opponent has more life than another of
//! your opponents, that attacking player draws a card and you put two +1/+1 counters on a creature
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreenaTheDemagogue
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::attack_group_at_opponent(Filter::Any) })
            .only_if(&Condition::HigherLifeThanAnotherOpponent(
                Players::ThatPlayer,
            ))
            .effect(&sequence(&[
                draw(ATTACKING_PLAYER, 1),
                choose(
                    you(),
                    permanents(creature_you_control()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::PlusOne, 2),
            ])),
    ])
    .card();
