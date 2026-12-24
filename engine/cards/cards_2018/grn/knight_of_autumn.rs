// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Autumn {1}{G}{W}
//! Creature — Dryad Knight, 2/1
//!
//! When this creature enters, choose one —
//! • Put two +1/+1 counters on this creature.
//! • Destroy target artifact or enchantment.
//! • You gain 4 life.
// End of the generated card header.
// Provisional (unread a3f7f662fcfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfAutumn
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 2), &[]),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )],
            ),
            Mode::new(&gain_life(you(), 4), &[]),
        ])),
    ])
    .card();
