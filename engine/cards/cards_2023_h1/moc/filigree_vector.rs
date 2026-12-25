// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Vector {3}{W}
//! Artifact Creature — Phyrexian Construct, 1/1
//!
//! When this creature enters, put a +1/+1 counter on each of any number of target creatures and a
//! charge counter on each of any number of target artifacts.
//! {1}, {T}, Sacrifice another artifact: Proliferate. (Choose any number of permanents and/or
//! players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 481c5818d1e1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiligreeVector
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&[
                TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ),
                TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                ),
            ])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                add_counters(nth_target(1), CounterKind::Charge, 1),
            ])),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&Effect::Proliferate),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
