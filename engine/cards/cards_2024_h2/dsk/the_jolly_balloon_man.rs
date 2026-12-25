// Generated from the card store by `just card header`: notes go below the end marker.
//! The Jolly Balloon Man {1}{R}{W}
//! Legendary Creature — Human Clown, 1/4
//!
//! Haste
//! {1}, {T}: Create a token that's a copy of another target creature you control, except it's a 1/1
//! red Balloon creature in addition to its other colors and types and it has flying and haste.
//! Sacrifice it at the beginning of the next end step. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

pub static CARD: CardDef = Printed::TheJollyBalloonMan
    .keywords(Keywords::HASTE)
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::AddColors(ColorWords::new(Colors::RED)),
        CopyChange::AddSubtype(Subtype::Balloon),
        CopyChange::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
    ])])
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
