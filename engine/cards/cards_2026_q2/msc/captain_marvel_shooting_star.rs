// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Marvel, Shooting Star {5}{W}{W}
//! Legendary Creature — Human Kree Hero, 6/6
//!
//! Flying
//! Whenever Captain Marvel enters or attacks, exile up to one target creature. That creature's
//! controller gains life equal to its power.
//! Whenever a creature other than Captain Marvel is exiled from the battlefield, you gain life
//! equal to its power.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
use vellum_card::SpecIx;
static PAIRED_EFFECT_0: Effect = sequence(&[
    exile(target()),
    Effect::GainLife {
        player: controller_of(target()),
        amount: Amount::Power(Objects::Target(SpecIx::new(0))),
    },
]);

pub static CARD: CardDef = Printed::CaptainMarvelShootingStar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::exiled_from_battlefield(Subject::Another(creature()))).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Power(Objects::TriggeredOn),
            },
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
