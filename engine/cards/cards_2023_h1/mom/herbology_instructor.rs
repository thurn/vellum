// Generated from the card store by `just card header`: notes go below the end marker.
//! Herbology Instructor {1}{G}
//! Creature — Treefolk Druid, 1/3
//!
//! When this creature enters, you gain 3 life.
//! {6}{B/P}: Transform this creature. Activate only as a sorcery. ({B/P} can be paid with either
//! {B} or 2 life.)
//!
//! Malady Invoker
//! Creature — Phyrexian Treefolk, 3/3
//!
//! When this creature transforms into Malady Invoker, target creature an opponent controls gets
//! -0/-X until end of turn, where X is this creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HerbologyInstructor,
    PrintedShape::HerbologyInstructor,
    &[
        Printed::HerbologyInstructor.abilities(&[
            when_enters(&gain_life(you(), 3)),
            Ability::activated(Cost::mana(mana("{B/P}{6}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::MaladyInvoker
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::pt_by(
                    &Amount::Fixed(0),
                    &Amount::Power(Objects::This),
                    PtSigns::PlusMinus,
                )],
                Duration::EndOfTurn,
            ))])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::Name)])]),
    ],
);
