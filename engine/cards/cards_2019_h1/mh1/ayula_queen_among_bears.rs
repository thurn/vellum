// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayula, Queen Among Bears {1}{G}
//! Legendary Creature — Bear, 2/2
//!
//! Whenever another Bear you control enters, choose one —
//! • Put two +1/+1 counters on target Bear.
//! • Target Bear you control fights target creature you don't control.
// End of the generated card header.
// Provisional (unread f6bfa71c3751, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Bear),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AyulaQueenAmongBears
    .abilities(&[
        Ability::triggered(&TRIGGER_0).choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 2),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Subtype(Subtype::Bear),
                )],
            ),
            Mode::new(
                &fight(target(), nth_target(1)),
                &[
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Subtype(Subtype::Bear),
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
                ],
            ),
        ])),
    ])
    .card();
