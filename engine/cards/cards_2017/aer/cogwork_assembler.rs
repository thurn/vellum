// Generated from the card store by `just card header`: notes go below the end marker.
//! Cogwork Assembler {3}
//! Artifact Creature — Assembly-Worker, 2/3
//!
//! {7}: Create a token that's a copy of target artifact. That token gains haste. Exile it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (unread 28fe7b4e2112, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CogworkAssembler
    .abilities(&[
        Ability::activated(Cost::mana(mana("{7}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                create_copy(you(), target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Token)),
        (1, Reference::It),
    ])])
    .card();
