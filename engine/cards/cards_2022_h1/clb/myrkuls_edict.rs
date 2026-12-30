// Generated from the card store by `just card header`: notes go below the end marker.
//! Myrkul's Edict {1}{B}
//! Sorcery
//!
//! Roll a d20.
//! 1—9 | Choose an opponent. That player sacrifices a creature of their choice.
//! 10—19 | Each opponent sacrifices a creature of their choice.
//! 20 | Each opponent sacrifices a creature with the greatest power among creatures that player
//! controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrkulsEdict
    .abilities(&[Ability::spell().effect(&Effect::roll_d(
        20,
        &[
            row(
                1,
                9,
                &[
                    choose_value(you(), ChosenKind::Opponent),
                    sacrifice_chosen(Players::Chosen, creature(), 1),
                ],
            ),
            row(10, 19, &[sacrifice_chosen(each_opponent(), creature(), 1)]),
            row(
                20,
                20,
                &[sacrifice_chosen(
                    each_opponent(),
                    Filter::All(&[
                        creature(),
                        Filter::GreatestOfController(Stat::Power, Types::CREATURE),
                    ]),
                    1,
                )],
            ),
        ],
    ))])
    .card();
