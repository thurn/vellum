// Generated from the card store by `just card header`: notes go below the end marker.
//! Gutsplitter Gang {3}{B}
//! Creature — Goblin Berserker, 6/6
//!
//! At the beginning of your first main phase, you may blight 2. If you don't, you lose 3 life. (To
//! blight 2, put two -1/-1 counters on a creature you control.)
// End of the generated card header.
// Provisional (unread d29f1ef16425, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GutsplitterGang
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .says_you()
            .effect(&sequence(&[
                may(
                    you(),
                    &Effect::Keyword(&KeywordEffect::Blight {
                        player: Players::You,
                        count: Amount::Fixed(2),
                    }),
                ),
                if_then(Condition::Not(&Condition::Did), &lose_life(you(), 3)),
            ])),
    ])
    .card();
