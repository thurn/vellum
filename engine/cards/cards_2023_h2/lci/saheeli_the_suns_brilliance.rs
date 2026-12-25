// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli, the Sun's Brilliance {U}{R}
//! Legendary Creature — Human Artificer, 2/2
//!
//! {U}{R}, {T}: Create a token that's a copy of another target creature or artifact you control,
//! except it's an artifact in addition to its other types. It gains haste. Sacrifice it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaheeliTheSunsBrilliance
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{R}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::ARTIFACT),
                    ]),
                    yours(),
                ]))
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
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();
