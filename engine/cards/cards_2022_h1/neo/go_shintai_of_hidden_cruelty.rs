// Generated from the card store by `just card header`: notes go below the end marker.
//! Go-Shintai of Hidden Cruelty {3}{B}
//! Legendary Enchantment Creature — Shrine, 2/2
//!
//! Deathtouch
//! At the beginning of your end step, you may pay {1}. When you do, destroy target creature with
//! toughness X or less, where X is the number of Shrines you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHRINES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Shrine),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::GoShintaiOfHiddenCruelty
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(
                        Stat::Toughness,
                        Comparison::AtMost,
                        StatValue::Amount(&Amount::Count(&SHRINES)),
                    ),
                ]),
            ))
            .effect(&destroy(target()))
            .where_x(),
    ])
    .card();
