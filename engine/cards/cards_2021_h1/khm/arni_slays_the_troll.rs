// Generated from the card store by `just card header`: notes go below the end marker.
//! Arni Slays the Troll {R}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Target creature you control fights up to one target creature you don't control.
//! II — Add {R}. Put two +1/+1 counters on up to one target creature you control.
//! III — You gain life equal to the greatest power among creatures you control.
// End of the generated card header.
// Provisional (unread 45e5dc694c18, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArniSlaysTheTroll
    .abilities(&[
        Ability::chapter(1)
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
        Ability::chapter(2)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
                add_counters(target(), CounterKind::PlusOne, 2),
            ])),
        Ability::chapter(3).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ),
        }),
    ])
    .card();
