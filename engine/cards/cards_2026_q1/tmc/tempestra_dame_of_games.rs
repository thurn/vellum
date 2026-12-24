// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempestra, Dame of Games {1}{R}
//! Legendary Creature — Elemental Illusion, 1/3
//!
//! {2}{R}, {T}, Sacrifice an artifact: Create a token that's a copy of another target creature you
//! control, except it isn't legendary. It gains haste. Sacrifice it at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (unread 628a9830cd50, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempestraDameOfGames
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            create_copy_except(you(), target(), ExceptIx::new(0)),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
