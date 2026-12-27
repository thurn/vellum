// Generated from the card store by `just card header`: notes go below the end marker.
//! Heat Shimmer {2}{R}
//! Sorcery
//!
//! Create a token that's a copy of target creature, except it has haste and "At the beginning of
//! the end step, exile this token."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeatShimmer
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&create_copy_except(you(), target(), ExceptIx::new(0)))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::AddKeywords(Keywords::HASTE),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&exile(this())),
    ])
    .card();
