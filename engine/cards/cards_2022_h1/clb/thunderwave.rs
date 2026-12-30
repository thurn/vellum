// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderwave {2}{R}{R}
//! Sorcery
//!
//! Roll a d20.
//! 1—9 | Thunderwave deals 3 damage to each creature.
//! 10—19 | You may choose a creature. Thunderwave deals 3 damage to each creature not chosen this
//! way.
//! 20 | Thunderwave deals 6 damage to each creature your opponents control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EACH: Objects = permanents(Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::Thunderwave
    .abilities(&[Ability::spell().effect(&Effect::roll_d(
        20,
        &[
            row(
                1,
                9,
                &[Effect::DealDamage {
                    to: Recipients::Permanents(EACH),
                    amount: Amount::Fixed(3),
                }],
            ),
            row(
                10,
                19,
                &[
                    may_choose(you(), EACH, Prompt::new(Purpose::Choose).most(1)),
                    Effect::DealDamage {
                        to: Recipients::Permanents(except_those(&EACH)),
                        amount: Amount::Fixed(3),
                    },
                ],
            ),
            row(
                20,
                20,
                &[Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                    amount: Amount::Fixed(6),
                }],
            ),
        ],
    ))])
    .card();
