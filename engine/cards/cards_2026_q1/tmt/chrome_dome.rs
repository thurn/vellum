// Generated from the card store by `just card header`: notes go below the end marker.
//! Chrome Dome {2}
//! Artifact Creature — Robot Ninja, 1/3
//!
//! Other artifact creatures you control get +1/+0.
//! {5}: Create a token that's a copy of another target artifact you control. That token gains
//! haste. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 0f6052996181, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromeDome
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::activated(Cost::mana(mana("{5}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                create_copy(you(), target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Token)),
        (1, Reference::It),
    ])])
    .card();
