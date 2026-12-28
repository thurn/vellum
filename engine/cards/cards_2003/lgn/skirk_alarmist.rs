// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Alarmist {1}{R}
//! Creature — Human Wizard, 1/2
//!
//! Haste
//! {T}: Turn target face-down creature you control face up. At the beginning of the next end step,
//! sacrifice it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirkAlarmist
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::FaceDown,
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                turn_face_up(target()),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();
