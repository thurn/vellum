// Generated from the card store by `just card header`: notes go below the end marker.
//! Huatli, Dinosaur Knight {4}{R}{W}
//! Legendary Planeswalker — Huatli, loyalty 4
//!
//! +2: Put two +1/+1 counters on up to one target Dinosaur you control.
//! −3: Target Dinosaur you control deals damage equal to its power to target creature you don't
//! control.
//! −7: Dinosaurs you control get +4/+4 until end of turn.
// End of the generated card header.
// Provisional (unread 79efd0417ab8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuatliDinosaurKnight
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::activated(Cost::loyalty(-3))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Dinosaur),
                        Filter::Whose(&Players::You),
                    ]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            )),
        Ability::activated(Cost::loyalty(-7)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dinosaur),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
