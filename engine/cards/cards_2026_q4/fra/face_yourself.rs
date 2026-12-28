// Generated from the card store by `just card header`: notes go below the end marker.
//! Face Yourself {5}{R}{R}
//! Sorcery
//!
//! For each creature target player controls, create a token that's a copy of that creature, except
//! it has haste and "At the beginning of the end step, if you don't control a planeswalker,
//! sacrifice this token."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaceYourself
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&create_copy_except(
            you(),
            permanents_controlled_by(&target_player(), creature()),
            ExceptIx::new(0),
        ))])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtMost,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice(this())),
    ])
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::HASTE),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();
