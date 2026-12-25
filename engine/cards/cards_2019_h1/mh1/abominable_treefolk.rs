// Generated from the card store by `just card header`: notes go below the end marker.
//! Abominable Treefolk {2}{G}{U}
//! Snow Creature — Treefolk, */*
//!
//! Trample
//! Abominable Treefolk's power and toughness are each equal to the number of snow permanents you
//! control.
//! When this creature enters, tap target creature an opponent controls. That creature doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 9a8450cc4fa4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbominableTreefolk
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
            )],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
    ])
    .card();
